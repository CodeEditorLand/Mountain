//! # Mountain::IPC::WindServiceHandlers::NativeHost::Quit
//!
//! ## What this is
//!
//! Wire method `nativeHost:quit`: saves state and exits gracefully (reason
//! `"IPCQuit"`, code 0); VS Code calls it from
//! `ILifecycleMainService.quit()` on Cmd+Q, File → Quit and the tray item.
//!
//! ## What it refuses
//!
//! - Nothing at this level: delegates to `Binary::Shutdown::Exit::Fn`.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	_Arguments:Vec<Value>,
) -> Result<Value, String> {
	dev_log!("lifecycle", "nativeHost:quit - exiting cleanly");

	crate::Binary::Shutdown::Exit::Fn(&ApplicationHandle, "IPCQuit", 0);

	Ok(Value::Null)
}
