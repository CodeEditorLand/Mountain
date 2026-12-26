//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardHas: report clipboard presence
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: handles wire method
//!   `nativeHost:hasClipboard`; returns `Ok(json!(false))`.
//! - `MUST` return `Ok`; the handler never produces `Err` (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - Does not inspect the clipboard; it always reports `false`.

/// Returns `false`; clipboard presence is not inspected.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	Ok(json!(false))
}

use serde_json::{Value, json};
