//! # Mountain::IPC::WindServiceHandlers::NativeHost::CloseWindow
//!
//! ## What this is
//!
//! Wire method `nativeHost:closeWindow`: destroys the main window, using
//! `destroy()` instead of `close()` so the `prevent_close` intercept in
//! `AppLifecycle` is not re-entered.
//!
//! ## What it refuses
//!
//! - A missing `main` window or destroy failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.destroy();
		},

		None => {},
	}

	Ok(Value::Null)
}
