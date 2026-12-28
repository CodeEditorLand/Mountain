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

	match (State.PID, State.URL.as_ref()) {
		(Some(PID), Some(URL)) => Some((PID, URL.clone())),

		_ => None,
	}
}

use super::SharedState;
