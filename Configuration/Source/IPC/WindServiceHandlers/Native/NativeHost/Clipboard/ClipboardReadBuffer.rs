//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardReadBuffer: read clipboard text as bytes
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: handles wire method
//!   `nativeHost:readClipboardBuffer`; returns the clipboard's text as a JSON
//!   array of UTF-8 bytes, or `[]` when the clipboard cannot be opened or read.
//! - `MUST` return `Ok`; failures yield an empty array, never `Err` (mechanism:
//!   `match` returning `Ok(json!([]))`).
//!
//! ## Limits
//!
//! - Does not implement a custom clipboard format; it ignores the requested
//!   format and treats clipboard text as the `code/file-list` payload.

/// Returns clipboard text as UTF-8 bytes, or `[]` on failure.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	match arboard::Clipboard::new() {
		Ok(mut Clipboard) => {
			match Clipboard.get_text() {
				Ok(Text) => Ok(json!(Text.into_bytes())),

				Err(_) => Ok(json!([])),
			}
		},

		Err(_) => Ok(json!([])),
	}
}

use serde_json::{Value, json};
