//! # Mountain::IPC::WindServiceHandlers::NativeHost::ToggleFullScreen
//!
//! ## What this is
//!
//! Wire method `nativeHost:toggleFullScreen`: toggles fullscreen mode on the
//! main Tauri webview window.
//!
//! ## What it refuses
//!
//! - A missing `main` window or set failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let IsFullscreen = Window.is_fullscreen().unwrap_or(false);

			let _ = Window.set_fullscreen(!IsFullscreen);
		},

		None => {},
	}

	Ok(Value::Null)
}
