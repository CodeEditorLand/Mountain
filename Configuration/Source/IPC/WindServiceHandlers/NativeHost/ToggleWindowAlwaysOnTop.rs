//! # Mountain::IPC::WindServiceHandlers::NativeHost::ToggleWindowAlwaysOnTop
//!
//! ## What this is
//!
//! Wire method `nativeHost:toggleWindowAlwaysOnTop`: toggles the always-on-top
//! flag on the main window through `HostProbe::Toggle_Always_On_Top`, which
//! owns the flag `nativeHost:isWindowAlwaysOnTop` reads.
//!
//! ## What it refuses
//!
//! - A missing `main` window: the flag still flips; returns the new value.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

pub fn Fn(ApplicationHandle:&AppHandle, command:&str) -> Result<Value, String> {
	dev_log!("window", "{}", command);

	super::HostProbe::Toggle_Always_On_Top(ApplicationHandle)
}
