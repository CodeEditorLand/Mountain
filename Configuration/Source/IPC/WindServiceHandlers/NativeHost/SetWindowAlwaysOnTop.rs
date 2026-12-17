//! # Mountain::IPC::WindServiceHandlers::NativeHost::SetWindowAlwaysOnTop
//!
//! ## What this is
//!
//! Wire method `nativeHost:setWindowAlwaysOnTop`: sets the always-on-top flag
//! on the main window from argument 0 (default `false`).
//!
//! ## What it refuses
//!
//! - A missing `main` window or set failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(
	ApplicationHandle:&AppHandle,

	command:&str,

	Arguments:&[Value],
) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	let OnTop = (Arguments)
		.get(0)
		.and_then(::serde_json::Value::as_bool)
		.unwrap_or(false);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_always_on_top(OnTop);
		},

		None => {},
	}

	Ok(Value::Null)
}
