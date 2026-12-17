//! # Mountain::IPC::WindServiceHandlers::UI::LifecycleRequestShutdown
//!
//! ## What this is
//!
//! Wire method `lifecycle:requestShutdown`: triggers the shared exit path with
//! reason `"LifecycleShutdown"` and exit code `0`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: delegates to `Binary::Shutdown::Exit::Fn`.

use serde_json::Value;
use tauri::AppHandle;

pub async fn Fn(ApplicationHandle:AppHandle) -> Result<Value, String> {
	crate::Binary::Shutdown::Exit::Fn(
		&ApplicationHandle,
		"LifecycleShutdown",
		0,
	);

	Ok(Value::Null)
}
