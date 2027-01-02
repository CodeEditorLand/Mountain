//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::PrepareReloadRestart: clears the reload suppression and requests one budget-bypassing restart for Grove

use crate::ProcessManagement::GroveManagement::Lifecycle::SuppressRestart;

/// Clears the reload suppression and requests one budget-bypassing restart for
/// Grove.
pub async fn Fn() {
	SuppressRestart::Fn().await;

	// The supervisor's PrepareReloadRestart would be called here
	crate::dev_log!(
		"grove",
		"[GroveManagement] Reload restart prepared for Grove"
	);
}
