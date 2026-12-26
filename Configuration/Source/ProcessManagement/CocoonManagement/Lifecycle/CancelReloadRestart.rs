//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::CancelReloadRestart: drop a reload request
//!
//! ## Contract
//!
//! - `Fn()`: drops a reload's one-shot restart request after the notification
//!   failed.
//!
//! ## Limits
//!
//! - Clears only `ForceRestart`.

/// Drops a reload's one-shot restart request after the notification failed.
pub async fn Fn() {

	super::super::super::State::CocoonState::Const.lock().await.ForceRestart =
		false;
}
