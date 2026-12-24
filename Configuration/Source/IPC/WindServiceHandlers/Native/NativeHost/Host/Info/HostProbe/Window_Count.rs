//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Window_Count::Fn: Window_Count
//!

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};

/// `nativeHost:getWindowCount`: the number of open Tauri windows (at least 1
/// while the app runs).
pub fn Fn(ApplicationHandle:&AppHandle) -> Result<Value, String> {
	Ok(json!(ApplicationHandle.webview_windows().len().max(1)))
}
