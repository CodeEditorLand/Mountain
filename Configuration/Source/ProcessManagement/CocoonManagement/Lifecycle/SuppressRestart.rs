//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::SuppressRestart: suppress respawn
//!
//! ## Contract
//!
//! - `Fn()`: marks the current exit as deliberate so the health monitor records
//!   it without scheduling a restart. Used by shutdown and close.
//!
//! ## Limits
//!
//! - Clears the one-shot `ForceRestart` flag; does not touch the child.

/// Marks the current exit as deliberate so the health monitor records it
/// without scheduling a restart. Used by shutdown and close.
pub async fn Fn() {

	let mut state = super::super::super::State::CocoonState::Const.lock().await;

	state.RestartSuppressed = true;

	state.ForceRestart = false;
}
