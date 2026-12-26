//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::AllowRestart: re-enable restarts
//!
//! ## Contract
//!
//! - `Fn()`: re-enables automatic restarts after a close whose notification
//!   failed; resets the restart count and clears suppression and force flags.
//!
//! ## Limits
//!
//! - Does not spawn a child by itself.

/// Re-enables automatic restarts after a close whose notification failed.
pub async fn Fn() {

	let mut state = super::super::super::State::CocoonState::Const.lock().await;

	state.RestartCount = 0;

	state.RestartSuppressed = false;

	state.ForceRestart = false;
}
