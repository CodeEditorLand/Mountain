//! # Mountain::IPC::WindServiceHandlers::NativeHost::Exit
//!
//! ## What this is
//!
//! Wire method `nativeHost:exit`: exits with the explicit code from argument 0
//! (default 0), reason `"IPCNativeHostExit"`; VS Code calls it from
//! `NativeHostMainService.exit(code)`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: delegates to `Binary::Shutdown::Exit::Fn`.

use serde_json::Value;
use tauri::AppHandle;

use crate::dev_log;

pub async fn Fn(
	ApplicationHandle:AppHandle,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Code =
		(Arguments).get(0).and_then(::serde_json::Value::as_i64).unwrap_or(0)
			as i32;

	dev_log!("lifecycle", "nativeHost:exit code={}", Code);

	crate::Binary::Shutdown::Exit::Fn(
		&ApplicationHandle,
		"IPCNativeHostExit",
		Code,
	);

	Ok(Value::Null)
}
