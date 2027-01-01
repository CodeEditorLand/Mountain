//! # LibraryMountain::Binary::Host::Tray::EnableTray::HideMainWindow: hide the main window
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>)`: hides the `main` webview window when it exists;
//!   failures are ignored.
//!
//! ## Limits
//!
//! - Best effort; no error channel.

/// Hides the `main` window when present.
pub(super) fn Fn(AppHandle: &tauri::AppHandle) {
	if let Some(Window) = AppHandle.get_webview_window("main") {
		let _ = Window.hide();
	}
}

use tauri::Manager;
