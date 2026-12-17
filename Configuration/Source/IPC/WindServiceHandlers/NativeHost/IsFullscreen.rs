//! # Mountain::IPC::WindServiceHandlers::NativeHost::IsFullscreen
//!
//! ## What this is
//!
//! Wire method `nativeHost:isFullscreen`: returns whether the `main` webview
//! window is fullscreen; a missing window returns `false` because this is a
//! read-only probe and should not error.
//!
//! ## What it refuses
//!
//! - Nothing at this level: window lookup failures yield `false`.

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	let Window = ApplicationHandle.get_webview_window("main");

	match Window {
		Some(W) => Ok(json!(W.is_fullscreen().unwrap_or(false))),

		None => Ok(json!(false)),
	}
}
