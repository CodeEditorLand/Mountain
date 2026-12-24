//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe::Is_Always_On_Top::Fn: Is_Always_On_Top
//!

/// `nativeHost:isWindowAlwaysOnTop`: the flag the toggle last set.
pub fn Fn() -> Result<Value, String> {
	Ok(json!(super::AlwaysOnTop::Const.load(Ordering::Relaxed)))
}

use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value, json};

use tauri::{AppHandle, Manager};
