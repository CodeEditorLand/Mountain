//! # LibraryMountain::Binary::Main::AppLifecycle::Close: CloseRequested intercept
//!
//! ## Contract
//!
//! - `Fn(MainWindow)`: when a window exists and `Gate::IsLandDisabled()` is
//!   false, intercepts `WindowEvent::CloseRequested`, prevents the close, and
//!   emits `sky://window/close-requested` to the webview so Cmd+W routes
//!   through the workbench instead of killing the window.
//! - `Disable=true` skips the intercept and logs it (Cmd+W closes natively).
//!
//! ## Limits
//!
//! - Does not build the window or handle the webview's close reply; Sky calls
//!   `nativeHost:closeWindow` for the final teardown.
//!
//! Because: on macOS Tauri maps Cmd+W to NSWindow's `performClose:` and the
//! menu wins the responder chain, so the webview never sees the keydown.

use crate::dev_log;

use super::Gate;

/// Installs the CloseRequested intercept on the main window when allowed.
pub fn Fn(MainWindow:Option<&tauri::WebviewWindow<tauri::Wry>>) {

	// -------------------------------------------------------------------------
	// [UI] [Window] Intercept CloseRequested so Cmd+W (and the macOS app
	// menu's Window > Close item) routes through the workbench instead of
	// killing the whole window.
	//
	// On macOS, Tauri 2.x installs a default app menu that maps Cmd+W to
	// NSWindow's `performClose:`. The webview's keydown handler never gets
	// the event because the menu wins the responder chain. The result the
	// user sees: hitting Cmd+W to close a tab nukes the entire editor.
	//
	// The fix is the standard Electron-style handshake:
	//   1. Mountain prevents the close.
	//   2. Mountain emits `sky://window/close-requested` to the webview.
	//   3. Sky listens, asks the workbench to close the active editor; if there
	//      is no active editor (or the workbench refuses), Sky calls
	//      `nativeHost:closeWindow`, which uses `WebviewWindow::destroy()` to
	//      tear the window down without re-firing CloseRequested.
	if let Some(MainWindow) = MainWindow {
		if Gate::IsLandDisabled() {
			dev_log!(
				"window",

				"[UI] [Window] Disable=true: CloseRequested intercept SKIPPED \
				 (Cmd+W will close window natively)"
			);
		} else {
			use tauri::Emitter;

			let CloseEmitter = MainWindow.clone();

			MainWindow.on_window_event(move |Event| {
				match Event {
					tauri::WindowEvent::CloseRequested { api, .. } => {
						api.prevent_close();

						let _ = CloseEmitter
							.emit("sky://window/close-requested", ());

						dev_log!(
							"window",

							"[UI] [Window] CloseRequested intercepted; forwarded \
							 to webview"
						);
					},

					_ => {},
				}
			});
		}
	}
}
