//! # Mountain::IPC::WindServiceHandlers::NativeHost::FocusWindow
//!
//! ## What this is
//!
//! Wire method `nativeHost:focusWindow`: sets focus on the main Tauri webview
//! window.
//!
//! ## What it refuses
//!
//! - A missing `main` window or focus failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_focus();
		},

		None => {},
	}

	Ok(Value::Null)
}
