//! # Mountain::IPC::WindServiceHandlers::NativeHost::SetTitle
//!
//! ## What this is
//!
//! Wire method `nativeHost:setTitle` / `window:setTitle`: sets the main window
//! title from the first argument (ignored when empty).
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

	let Title = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	if !Title.is_empty() {
		match ApplicationHandle.get_webview_window("main") {
			Some(Win) => {
				let _ = Win.set_title(&Title);
			},

			None => {},
		}
	}

	Ok(Value::Null)
}
