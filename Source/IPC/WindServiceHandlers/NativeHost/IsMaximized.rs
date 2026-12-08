//! Wire method: `nativeHost:isMaximized`.
//! Returns true if the `main` webview window is maximized. Missing window
//! returns false (matches VS Code's behaviour on orphaned calls).

use serde_json::{Value, json};
use tauri::{AppHandle, Manager};

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	let Window = ApplicationHandle.get_webview_window("main");

	match Window {
	Some(W) => {
			Ok(json!(W.is_maximized().unwrap_or(false)))
	
	},

	None => {
			Ok(json!(false))
	
	}}
}
