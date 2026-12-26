//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::Stop: stop server
//!
//! ## Contract
//!
//! - `Fn()`: kills the stored vanilla server child, if any.
//!
//! ## Limits
//!
//! - Clears the stored child, pid and URL even when `start_kill` fails.

/// Kills the stored vanilla server child, if any.
pub fn Fn() {

	let Ok(mut State) = SharedState::Const.lock() else {
		return;
	};

	if let Some(Child) = State.Child.as_mut() {
		if let Err(Error) = Child.start_kill() {
			dev_log!(
				"lifecycle",

				"warn: [ServerManagement] Failed to kill vanilla server: {}",

				Error
			);
		}
	}

	State.Child = None;

	State.Pid = None;

	State.URL = None;
}

use super::SharedState;

use crate::dev_log;
