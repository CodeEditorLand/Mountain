//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Geometry::IsMaximized: main-window maximize query
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: AppHandle) -> Result<Value, String>`: returns
//!   whether the `main` webview window is maximized.
//! - Refuses a missing `main` window or an `is_maximized` error when ...
//!   returns `false` (mechanism: `match` arm and `unwrap_or(false)`).
//!
//! ## Limits
//!
//! - Cannot distinguish a missing window from a non-maximized window.
//! - Read-only probe; always `Ok`, never `Err`.

/// Reports whether the main window is maximized, `false` when unavailable.
pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {

	match ApplicationHandle.get_webview_window("main") {
		Some(W) => Ok(json!(W.is_maximized().unwrap_or(false))),

		None => Ok(json!(false)),
	}
}

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};
