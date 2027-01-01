//! # LibraryMountain::Binary::Host::Tray::EnableTray::RevealMainWindow: reveal the main window
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>)`: shows, unminimizes and focuses the `main` webview
//!   window when it exists; failures are ignored.
//!
//! ## Limits
//!
//! - Best effort; no error channel.

/// Shows, unminimizes and focuses the `main` window when present.
pub(super) fn Fn(AppHandle:&tauri::AppHandle) {

	if let Some(Window) = AppHandle.get_webview_window("main") {
		let _ = Window.show();

		let _ = Window.unminimize();

		let _ = Window.set_focus();
	}
}

use tauri::Manager;
