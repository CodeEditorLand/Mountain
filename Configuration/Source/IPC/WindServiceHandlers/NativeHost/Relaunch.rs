//! # Mountain::IPC::WindServiceHandlers::NativeHost::Relaunch
//!
//! ## What this is
//!
//! Wire method `nativeHost:relaunch`: restarts the process with the same argv
//! via `AppHandle::restart()`; VS Code calls it from
//! `ILifecycleMainService.relaunch()` (extension update, "Restart to Apply",
//! post-crash self-restart).
//!
//! ## What it refuses
//!
//! - Returning normally: `restart()` exits the process internally.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	dev_log!("lifecycle", "nativeHost:relaunch - restarting process");

	// restart() calls std::process::exit internally - return type is `!`
	// which coerces to Result<Value, String>, so no Ok() needed.
	ApplicationHandle.restart()
}
