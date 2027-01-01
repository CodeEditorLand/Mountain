//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::CloseWindow: destroy main window
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle, command: &str) -> Result<Value,
//!   String>`: logs `command` under the `window` topic and destroys the `main`
//!   webview window via `WebviewWindow::destroy`.
//! - `MUST` use `destroy()` rather than `close()` so the `CloseRequested` /
//!   `prevent_close` intercept in `AppLifecycle` is not re-entered.
//! - Refuses a missing `main` window or a `destroy` failure when ... returns
//!   `null` without an error (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Only affects the window named `main`.
//! - Does not confirm the window was destroyed; always returns `null` and never
//!   `Err`.

/// Destroys the main window after logging the command name.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.destroy();
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:CloseWindow",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
