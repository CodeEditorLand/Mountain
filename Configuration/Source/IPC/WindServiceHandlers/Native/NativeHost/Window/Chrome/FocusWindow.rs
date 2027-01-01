//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::FocusWindow: focus main window
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle, command: &str) -> Result<Value,
//!   String>`: logs `command` under the `window` topic and calls `set_focus` on
//!   the `main` webview window.
//! - Refuses a missing `main` window or a focus failure when ... returns `null`
//!   without an error (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Only affects the window named `main`.
//! - Does not confirm focus changed; always returns `null` and never `Err`.

/// Focuses the main window after logging the command name.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_focus();
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:FocusWindow",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
