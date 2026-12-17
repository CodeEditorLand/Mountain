//! # Mountain::IPC::WindServiceHandlers::NativeHost::UnmaximizeWindow
//!
//! ## What this is
//!
//! Wire method `nativeHost:unmaximizeWindow`: unmaximizes the main window and
//! emits `sky://window/maximize-changed` (`false`) for Wind's listen() bridge.
//!
//! ## What it refuses
//!
//! - A missing `main` window or unmaximize failure: ignored; the event still
//!   fires and `null` is returned.

use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.unmaximize();
		},

		None => {},
	}

	let _ = ApplicationHandle.emit("sky://window/maximize-changed", false);

	Ok(Value::Null)
}
