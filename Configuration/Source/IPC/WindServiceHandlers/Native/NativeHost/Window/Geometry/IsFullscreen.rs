//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::IsFullscreen: main-window fullscreen query
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle) -> Result<Value, String>`: returns
//!   whether the `main` webview window is fullscreen.
//! - Refuses a missing `main` window or an `is_fullscreen` error when ...
//!   returns `false` (mechanism: `match` arm and `unwrap_or(false)`).
//!
//! ## Limits
//!
//! - Cannot distinguish a missing window from a non-fullscreen window.
//! - Read-only probe; always `Ok`, never `Err`.

/// Reports whether the main window is fullscreen, `false` when unavailable.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	match ApplicationHandle.get_webview_window("main") {
		Some(W) => Ok(json!(W.is_fullscreen().unwrap_or(false))),

		None => Ok(json!(false)),
	}
}

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};
