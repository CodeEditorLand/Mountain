//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYFreePortKillProcess: kill port holder
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: reads the port from
//!   `Arguments[0]`, discovers listener PIDs through
//!   `Hosted::Platform::Process::Sweep::Listener_PIDs::Fn(Port)` and tree
//!   terminates every live candidate through
//!   `Hosted::Platform::Process::Native::Terminate_Tree::Fn(PID, Grace)`,
//!   returning `null`.
//! - `MUST` treat port `0` as a no-op and return `null`.
//! - Refuses a non-Unix target by compiling the kill block out (mechanism:
//!   `#[cfg(unix)]`), returning `null`.
//! - `MUST` keep this product's explicit blind-port-kill exception: the shared
//!   `Sweep::Sweep_Listener` intentionally refuses unverified kills, while this
//!   terminal cleanup terminates live listeners on the port without verifying
//!   their image or command line.
//!
//! ## Limits
//!
//! - Casts the argument to `u16`, so ports above 65535 wrap.
//! - Ignores discovery and termination failures; never reports whether anything
//!   was killed.
//! - `Sweep::Listener_PIDs` discovers listeners on Linux and Windows only, so
//!   other Unix targets keep the product `lsof -t -i :<Port>` discovery fallback
//!   through `Hosted::Process::Run::Await`; Windows stays a no-op for parity.
//! - Owner gap: macOS `Sweep::Listener_PIDs` support would need socket-info ABI
//!   definitions (`PROC_PIDFDSOCKETINFO` and its socket structs) that libc does
//!   not expose; the product keeps the `lsof` fallback instead of risky FFI.
//! - Linux discovery returns LISTEN-socket owners only (`Sweep::Listener_PIDs`)
//!   rather than every `lsof -i :<Port>` connection match; macOS/other Unix keep
//!   the lsof discovery fallback.
//! - Termination uses the shared `SIGTERM`/grace/`SIGKILL` tree sequence instead
//!   of immediate `kill -9`, and blocks up to that grace per candidate.
//! - Never returns `Err`.

/// Kills processes holding the TCP port in `Arguments[0]` on Unix; returns
/// `null`.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let Port = ArgU64(&Arguments, 0) as u16;

	if Port > 0 {
		#[cfg(unix)]
		{
			let Candidates =
				Hosted::Platform::Process::Sweep::Listener_PIDs::Fn(Port);

			#[cfg(not(target_os = "linux"))]
			let Candidates = if Candidates.is_empty() {
				match Hosted::Process::Run::Await(
					&Hosted::Process::Specification::Specification::New("lsof").With_Arguments(
						[
							String::from("-t"),
							String::from("-i"),
							format!(":{Port}"),
						],
					),
					&Hosted::Process::Cancellation::New(),
				)
				.await
				{
					Ok(Outcome) => Outcome
						.Stdout
						.Text()
						.split_whitespace()
						.filter_map(|Each| Each.parse::<u32>().ok())
						.collect(),

					Err(_) => Candidates,
				}
			} else {
				Candidates
			};

			let Grace = Hosted::Process::Specification::Specification::New("").KillGrace;

			for PID in Candidates {
				if Kill_Candidate(PID) {
					// swallow-policy: justified: cleanup tree termination of a
					// stale local PTY listener; a failed signal is an expected
					// failure when it already exited
					let _ = Hosted::Platform::Process::Native::Terminate_Tree::Fn(
						PID, Grace,
					);
				}
			}
		}
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:LocalPTYFreePortKillProcess",
		),
	)
}

/// Whether a discovered listener PID is a termination candidate: not `0`, not
/// this process, and still alive.
fn Kill_Candidate(PID: u32) -> bool {
	PID != 0
		&& PID != std::process::id()
		&& Hosted::Platform::Process::Native::Is_Alive::Fn(PID)
}

#[cfg(test)]
mod Test {
	use super::Kill_Candidate;

	#[test]
	fn Kill_Candidate_Refuses_Zero_And_Self() {
		assert!(!Kill_Candidate(0));

		assert!(!Kill_Candidate(std::process::id()));
	}
}

use serde_json::{Value, json};

use crate::IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgU64::Fn as ArgU64;
