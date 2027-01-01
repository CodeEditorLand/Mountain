//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::CancelReloadRestart: cancel reload restart

/// Drops a failed reload restart request for Grove.
pub async fn Fn() {
	crate::dev_log!(
		"grove",
		"[GroveManagement] Reload restart cancelled for Grove"
	);
}
