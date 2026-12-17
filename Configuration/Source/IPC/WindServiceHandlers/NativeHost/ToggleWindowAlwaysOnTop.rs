//! # Mountain::IPC::WindServiceHandlers::NativeHost::ToggleWindowAlwaysOnTop
//!
//! ## What this is
//!
//! Wire method `nativeHost:toggleWindowAlwaysOnTop`: toggles the always-on-top
//! flag on the main window, tracking state in a static `AtomicBool` when no
//! Cocoon round-trip is available.
//!
//! ## What it refuses
//!
//! - A missing `main` window: the flag still flips; returns `null`.

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	static ALWAYS_ON_TOP:AtomicBool = AtomicBool::new(false);

	let Next = !ALWAYS_ON_TOP.fetch_xor(true, Ordering::Relaxed);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_always_on_top(Next);
		},

		None => {},
	}

	Ok(Value::Null)
}
