//! # Mountain::IPC::WindServiceHandlers::NativeHost::IsMaximized
//!
//! ## What this is
//!
//! Wire method `nativeHost:isMaximized`: returns whether the `main` webview
//! window is maximized; a missing window returns `false`, matching VS Code's
//! behaviour on orphaned calls.
//!
//! ## What it refuses
//!
//! - Nothing at this level: window lookup failures yield `false`.

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	let Window = ApplicationHandle.get_webview_window("main");

	match Window {
		Some(W) => Ok(json!(W.is_maximized().unwrap_or(false))),

		None => Ok(json!(false)),
	}
}
