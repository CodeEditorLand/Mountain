//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Window::Chrome::OnDidChangeMaximizeState: maximize bridge
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle, Arguments: &[Value]) -> Result<Value,
//!   String>`: emits `sky://window/maximize-changed` with argument 0 as the
//!   payload (`null` when absent) and returns `null`.
//! - `MUST` forward the payload unchanged (mechanism: cloned argument passed
//!   directly to `emit`).
//! - Refuses an emission failure when ... ignored, returning `null` (mechanism:
//!   `let _`).
//!
//! ## Limits
//!
//! - Does not validate the payload shape.
//! - Does not confirm any listener received the event; always `null` and never
//!   `Err`.

/// Forwards the maximize-state payload to `sky://window/maximize-changed`.
pub fn Fn(
	ApplicationHandle:&AppHandle,

	Arguments:&[Value],
) -> Result<Value, String> {

	let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

	let _ = ApplicationHandle.emit("sky://window/maximize-changed", &Payload);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"NativeHost:OnDidChangeMaximizeState",
		),
	)
}

use serde_json::Value;

use tauri::{AppHandle, Emitter};
