//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::MinimizeWindow: minimize main window
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle, command: &str) -> Result<Value,
//!   String>`: logs `command` under the `window` topic and calls `minimize` on
//!   the `main` webview window.
//! - Refuses a missing `main` window or a minimize failure when ... returns
//!   `null` without an error (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Only affects the window named `main`.
//! - Does not confirm the window was minimized; always returns `null` and never
//!   `Err`.

/// Minimizes the main window after logging the command name.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.minimize();
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:MinimizeWindow",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
