//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::Stop: stop server
//!
//! ## Contract
//!
//! - `Fn()`: asks the shared process supervisor to stop the `"server"` child
//!   (`Supervisor::Stop`): the active run is cancelled, the PID-scoped named
//!   lease is released (closing the Windows kill-on-close job / terminating the
//!   Unix process group) and `Terminate_Tree` is the fallback; a named-lease
//!   release remains as a fallback for a lease held without a live supervisor
//!   entry; then clears the stored supervisor handle, pid and URL.
//!
//! ## Limits
//!
//! - Synchronous by design (shutdown callers call it without awaiting); the
//!   supervisor actor reaps the child asynchronously. Clears the stored state
//!   even when the supervisor has no entry.

/// Stops the stored vanilla server child, if any.
pub fn Fn() {

	let _ = Hosted::Platform::Process::Supervisor::Stop("server");

	let _ = Hosted::Platform::Process::Registry::Release("server");

	let Ok(mut State) = SharedState::Const.lock() else {
		return;
	};

	State.Supervisor = None;

	State.PID = None;

	State.URL = None;
}

use super::SharedState;
