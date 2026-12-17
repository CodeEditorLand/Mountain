//! # Mountain::IPC::WindServiceHandlers::NativeHost::MinimizeWindow
//!
//! ## What this is
//!
//! Wire method `nativeHost:minimizeWindow`: minimizes the main Tauri webview
//! window.
//!
//! ## What it refuses
//!
//! - A missing `main` window or minimize failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.minimize();
		},

		None => {},
	}

	Ok(Value::Null)
}
