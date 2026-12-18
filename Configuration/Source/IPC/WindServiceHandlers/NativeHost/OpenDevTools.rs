//! # Mountain::IPC::WindServiceHandlers::NativeHost::OpenDevTools
//!
//! ## What this is
//!
//! Wire method `nativeHost:openDevTools`: opens the WebKit inspector for the
//! main window (requires the `devtools` Tauri feature).
//!
//! ## What it refuses
//!
//! - A missing `main` window: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	dev_log!(
		"devtools",
		"{}",
		Store::Vocabulary::IPC::Native_Host_Open_Dev_Tools
	);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			Window.open_devtools();
		},

		None => {},
	}

	Ok(Value::Null)
}
