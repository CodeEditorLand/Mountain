//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardWriteBuffer
//!
//! ## What this is
//!
//! Wire method `nativeHost:writeClipboardBuffer` with arguments
//! `[format: string, buffer: number[]]`: arboard 3.x has no custom-format
//! buffer API; for `"code/file-list"` the byte array is decoded to text and
//! written as text.
//!
//! ## What it refuses
//!
//! - Other formats: silently dropped; `Ok(Null)` is the contract return (the
//!   current stub returns `Null` unconditionally).

use serde_json::Value;

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	Ok(Value::Null)
}
