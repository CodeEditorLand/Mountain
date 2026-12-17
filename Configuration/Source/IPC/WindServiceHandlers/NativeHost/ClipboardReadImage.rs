//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardReadImage
//!
//! ## What this is
//!
//! Wire method `nativeHost:readImage`: reads the clipboard image (RGBA8) via
//! `arboard` and re-encodes it as PNG bytes in a JSON array of `u8` that Wind
//! deserialises as `new Uint8Array(arr)`.
//!
//! ## What it refuses
//!
//! - Clipboard or encoding errors: returns `[]`; the current stub returns
//!   `[]` unconditionally.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	Ok(json!([]))
}
