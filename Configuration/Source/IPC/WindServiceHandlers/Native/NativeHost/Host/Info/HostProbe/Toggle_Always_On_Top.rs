//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Toggle_Always_On_Top::Fn: Toggle_Always_On_Top
//!

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

/// Toggle the main window's always-on-top flag and return the new value.
pub fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<Value, String> {
	let Next = !super::AlwaysOnTop::Const.fetch_xor(true, Ordering::Relaxed);

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_always_on_top(Next);
		},

		None => {},
	}

	Ok(json!(Next))
}
