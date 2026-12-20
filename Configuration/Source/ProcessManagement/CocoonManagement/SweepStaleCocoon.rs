//! # Mountain::ProcessManagement::CocoonManagement::SweepStaleCocoon: pre-boot port sweep
//!
//! ## Contract
//!
//! - `Fn(<Port>)`: TCP-probes `127.0.0.1:<Port>`; when a listener answers,
//!   resolves its PID via `lsof -nP -iTCP:<Port> -sTCP:LISTEN -t`, sends
//!   SIGTERM, waits 500 ms, and sends SIGKILL if the PID is still alive.
//! - `MUST` skip any resolved PID equal to Mountain's own process id.
//! - `MUST` run the blocking probe/kill sequence under `block_in_place` on a
//!   multi-thread Tokio runtime, and inline otherwise.
//! - Refuses a clean port, missing `lsof`, non-zero `lsof` exit, or no PID by
//!   logging and returning without killing (mechanism: `Result`/`match` early
//!   returns).
//!
//! ## Limits
//!
//! - Best-effort only: a failure does not abort Mountain boot; an EADDRINUSE
//!   may still surface later from Cocoon's bootstrap.
//! - Does not guarantee the listener dies; the `kill` status is ignored.
//! - Does not verify a resolved PID belongs to Cocoon beyond excluding
//!   Mountain's own PID.
//!
//! Implementation detail: `SweepBlocking` is a private helper used only by
//! `Fn`.

use crate::dev_log;

/// Sweeps a stale listener on `Port` before Cocoon boots.
pub(crate) fn Fn(Port:u16) {
	match tokio::runtime::Handle::try_current() {
		Ok(Handle)
			if Handle.runtime_flavor()
				== tokio::runtime::RuntimeFlavor::MultiThread =>
		{
			tokio::task::block_in_place(|| SweepBlocking(Port));
		},

		_ => SweepBlocking(Port),
	}
}

/// TCP-probes `Port`, resolves any listener PID via `lsof`, and kills it.
fn SweepBlocking(Port:u16) {
	use std::{
		net::{SocketAddr, TcpStream},
		time::Duration,
	};

	let Addr = SocketAddr::from(([127, 0, 0, 1], Port));

	// Cheap liveness probe. Timeout is aggressive - zombie ports answer
	// immediately; a clean port is ECONNREFUSED and returns instantly.
	let Probe = TcpStream::connect_timeout(&Addr, Duration::from_millis(200));

	if Probe.is_err() {
		dev_log!(
			"cocoon",
			"[CocoonSweep] Port {} is clean (no prior listener).",
			Port
		);

		return;
	}

	dev_log!(
		"cocoon",
		"[CocoonSweep] Port {} has a listener - attempting to resolve owner \
		 via lsof.",
		Port
	);

	// `lsof -nP -iTCP:<port> -sTCP:LISTEN -t` → one PID per line.
	let LsofOutput = std::process::Command::new("lsof")
		.args(["-nP", &format!("-iTCP:{}", Port), "-sTCP:LISTEN", "-t"])
		.output();

	let Output = M!(Take_Ok(LsofOutput, O, Error, {
		dev_log!(
			"cocoon",
			"warn: [CocoonSweep] lsof unavailable ({}). Skipping sweep; \
			 Cocoon spawn may fail with EADDRINUSE.",
			Error
		);

		return;
	}));

	if !Output.status.success() {
		dev_log!(
			"cocoon",
			"warn: [CocoonSweep] lsof exited non-zero. Skipping sweep."
		);

		return;
	}

	let Stdout = String::from_utf8_lossy(&Output.stdout);

	let Pids:Vec<i32> =
		Stdout.lines().filter_map(|L| L.trim().parse::<i32>().ok()).collect();

	if Pids.is_empty() {
		dev_log!(
			"cocoon",
			"warn: [CocoonSweep] Port {} answered but lsof found no LISTEN \
			 PID - giving up.",
			Port
		);

		return;
	}

	// Guard against self-kill. Mountain currently binds 50051, not Cocoon's
	// 50052, but belt-and-braces for future refactors.
	let SelfPID = std::process::id() as i32;

	for PID in Pids {
		if PID == SelfPID {
			dev_log!(
				"cocoon",
				"warn: [CocoonSweep] Port {} owned by Mountain itself (PID \
				 {}); refusing to kill.",
				Port,
				PID
			);

			continue;
		}

		dev_log!(
			"cocoon",
			"[CocoonSweep] Killing stale PID {} (SIGTERM).",
			PID
		);

		let _ =
			std::process::Command::new("kill").arg(PID.to_string()).status();

		std::thread::sleep(Duration::from_millis(500));

		// Recheck - if still alive, escalate.
		let StillAlive = std::process::Command::new("kill")
			.args(["-0", &PID.to_string()])
			.status()
			.map(|S| S.success())
			.unwrap_or(false);

		if StillAlive {
			dev_log!(
				"cocoon",
				"warn: [CocoonSweep] PID {} survived SIGTERM; sending SIGKILL.",
				PID
			);

			let _ = std::process::Command::new("kill")
				.args(["-9", &PID.to_string()])
				.status();

			std::thread::sleep(Duration::from_millis(200));
		}

		dev_log!("cocoon", "[CocoonSweep] PID {} reaped.", PID);
	}
}
