//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::CancelReloadRestart: drops a failed reload restart request for Grove

/// Drops a failed reload restart request for Grove.
pub async fn Fn() {
	crate::dev_log!(
		"grove",
		"[GroveManagement] Reload restart cancelled for Grove"
	);
}
