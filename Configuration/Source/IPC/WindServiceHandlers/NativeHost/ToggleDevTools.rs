//! # Mountain::IPC::WindServiceHandlers::NativeHost::ToggleDevTools
//!
//! ## What this is
//!
//! Wire method `nativeHost:toggleDevTools`: opens the inspector if closed,
//! closes it if open (Help → Toggle Developer Tools).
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
		Store::Vocabulary::IPC::Native_Host_Toggle_Dev_Tools
	);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			if Window.is_devtools_open() {
				Window.close_devtools();
			} else {
				Window.open_devtools();
			}
		},

		None => {},
	}

	Ok(Value::Null)
}
