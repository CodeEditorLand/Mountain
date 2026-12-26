//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::Status: server status
//!
//! ## Contract
//!
//! - `Fn() -> Option<(u32, String)>`: current server PID and URL, when running.
//!
//! ## Limits
//!
//! - Returns `None` when either the pid or the URL is absent.

/// Current server PID and URL, when running.
pub fn Fn() -> Option<(u32, String)> {

	let State = SharedState::Const.lock().ok()?;

	match (State.Pid, State.URL.as_ref()) {
		(Some(Pid), Some(URL)) => Some((Pid, URL.clone())),

		_ => None,
	}
}

use super::SharedState;
