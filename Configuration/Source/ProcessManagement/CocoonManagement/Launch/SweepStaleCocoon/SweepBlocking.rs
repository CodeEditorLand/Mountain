//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::SweepStaleCocoon::SweepBlocking: blocking probe and kill
//!
//! ## Contract
//!
//! - `Fn(<Port>)`: TCP-probes `127.0.0.1:<Port>`; when a listener answers,
//!   resolves its PID via `lsof -nP -iTCP:<Port> -sTCP:LISTEN -t`, sends
//!   SIGTERM, waits 500 ms, and sends SIGKILL if the PID is still alive.
//! - `MUST` skip any resolved PID equal to Mountain's own process id.
//! - Refuses a clean port, missing `lsof`, non-zero `lsof` exit, or no PID by
//!   logging and returning without killing (mechanism: `Result`/`match` early
//!   returns).
//!
//! ## Limits
//!
//! - Does not guarantee the listener dies; the `kill` status is ignored.
//! - Does not verify a resolved PID belongs to Cocoon beyond excluding
//!   Mountain's own PID.

/// TCP-probes `Port`, resolves any listener PID via `lsof`, and kills it.
pub(crate) fn Fn(Port:u16) {

	// Cheap liveness probe. Timeout is aggressive - zombie ports answer
	// immediately; a clean port is ECONNREFUSED and returns instantly.

	if TcpStream::connect_timeout(
		&SocketAddr::from(([127, 0, 0, 1], Port)),

		Duration::from_millis(200),
	)
	.is_err()

	{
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
	let LsofOutput = crate::ProcessManagement::HiddenCommand::Std("lsof")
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

	use std::{
		net::{SocketAddr, TcpStream},
		time::Duration,
	};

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

		let _ = crate::ProcessManagement::HiddenCommand::Std("kill")
			.arg(PID.to_string())
			.status();

		std::thread::sleep(Duration::from_millis(500));

		// Recheck - if still alive, escalate.

		if crate::ProcessManagement::HiddenCommand::Std("kill")
			.args(["-0", &PID.to_string()])
			.status()
			.map(|S| S.success())
			.unwrap_or(false)

		{
			dev_log!(
				"cocoon",

				"warn: [CocoonSweep] PID {} survived SIGTERM; sending SIGKILL.",

				PID
			);

			let _ = crate::ProcessManagement::HiddenCommand::Std("kill")
				.args(["-9", &PID.to_string()])
				.status();

			std::thread::sleep(Duration::from_millis(200));
		}

		dev_log!("cocoon", "[CocoonSweep] PID {} reaped.", PID);
	}
}

use crate::dev_log;
