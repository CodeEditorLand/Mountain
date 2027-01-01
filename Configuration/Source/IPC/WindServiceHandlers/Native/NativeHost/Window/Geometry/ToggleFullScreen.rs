//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::ToggleFullScreen: toggles fullscreen
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle, command) -> Result<Value, String>`: logs `command`,
//!   reads `is_fullscreen` (default `false` on error) and sets the opposite
//!   state on the `main` window; returns `null`.
//! - `MUST` ignore a missing `main` window and a `set_fullscreen` failure,
//!   still returning `Ok(Value::Null)` (mechanism: `match` arm and ignored
//!   `Result`).
//!
//! ## Limits
//!
//! - A failed `is_fullscreen` query is treated as not fullscreen, so the toggle
//!   sets fullscreen on.

/// Toggles fullscreen on the `main` window.
///
/// Always returns `Ok(Value::Null)`.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	command: &str,
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let IsFullscreen = Window.is_fullscreen().unwrap_or(false);

			let _ = Window.set_fullscreen(!IsFullscreen);
		},

		None => {},
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:ToggleFullScreen",
		),
	)
}

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;
