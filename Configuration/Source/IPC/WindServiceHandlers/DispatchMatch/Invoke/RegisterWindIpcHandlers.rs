//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::RegisterWindIpcHandlers: log handler registration
//!

/// Logs handler registration and returns `Ok(())`; handlers are registered by
/// the Tauri `invoke_handler!` macro in the main binary.
pub fn Fn(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "registering IPC handlers");

	// Note: These handlers are automatically registered when included in the
	// Tauri invoke_handler macro in the main binary

	Ok(())
}

use crate::dev_log;
