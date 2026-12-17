//! # Mountain::IPC::WindServiceHandlers::NativeHost::SetMinimumSize
//!
//! ## What this is
//!
//! Wire method `nativeHost:setMinimumSize`: enforces a minimum window size
//! (arguments default 400×300) so the workbench never collapses to 1×1.
//!
//! ## What it refuses
//!
//! - A missing `main` window or set failure: ignored; returns `null`.

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_u64_or;

pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {
	let Width = arg_u64_or(Arguments, 0, 400) as u32;

	let Height = arg_u64_or(Arguments, 1, 300) as u32;

	match ApplicationHandle.get_webview_window("main") {
		Some(Window) => {
			let _ = Window.set_min_size(Some(tauri::Size::Physical(
				tauri::PhysicalSize { width:Width, height:Height },
			)));
		},

		None => {},
	}

	Ok(Value::Null)
}
