//! # Mountain::IPC::WindServiceHandlers::NativeHost::OnDidChangeMaximizeState
//!
//! ## What this is
//!
//! Wire method `nativeHost:onDidChangeMaximizeState`: bridge where Cocoon
//! notifies Mountain of maximize-state changes; forwards the payload to Sky as
//! `sky://window/maximize-changed`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `null` returned.

use serde_json::Value;
use tauri::{AppHandle, Emitter};

pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {
	let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

	let _ = ApplicationHandle.emit("sky://window/maximize-changed", &Payload);

	Ok(Value::Null)
}
