//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::Stop: stop server
//!
//! ## Contract
//!
//! - `Fn()`: releases any `"server"` process lease, terminates the stored
//!   vanilla server child's whole process tree through
//!   `Hosted::Platform::Process::Terminate_Tree` (Windows Toolhelp descendant
//!   walk + `TerminateProcess`; Unix process-group termination), then sends the
//!   direct-child kill (`start_kill`) as a belt-and-braces fallback.
//!
//! ## Limits
//!
//! - Clears the stored child, pid and URL even when termination fails.

/// Kills the stored vanilla server child, if any.
pub fn Fn() {
	let _ = Hosted::Platform::Process::Registry::Release("server");

	let Ok(mut State) = SharedState::Const.lock() else {
		return;
	};

	if let Some(PID) = State.Child.as_ref().and_then(|Child| Child.id()) {
		let _ = Hosted::Platform::Process::Terminate_Tree(
			PID,
			std::time::Duration::from_millis(500),
		);
	}

	if let Some(Child) = State.Child.as_mut() {
		M!(Child.start_kill() |> Best_Effort(|Error| dev_log!(
			"lifecycle",

			"warn: [ServerManagement] Failed to kill vanilla server: {}",

			Error
		)));
	}

	State.Child = None;

	State.PID = None;

	State.URL = None;
}

use super::SharedState;
use crate::dev_log;
