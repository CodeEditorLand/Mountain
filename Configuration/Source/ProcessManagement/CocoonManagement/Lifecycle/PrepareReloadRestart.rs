//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::PrepareReloadRestart: arm a reload restart
//!
//! ## Contract
//!
//! - `Fn()`: prepares a user-initiated reload by clearing the shutdown
//!   suppression and requesting one restart even when the crash-loop budget is
//!   exhausted.
//!
//! ## Limits
//!
//! - Only arms the flags; the health monitor schedules the respawn.

/// Prepares a user-initiated reload: clears the shutdown suppression and
/// requests one restart even when the crash-loop budget is exhausted.
pub async fn Fn() {

	let mut state = super::super::super::State::CocoonState::Const.lock().await;

	state.RestartSuppressed = false;

	state.ForceRestart = true;
}
