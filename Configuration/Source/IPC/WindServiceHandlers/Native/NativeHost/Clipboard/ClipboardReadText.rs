//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardReadText: clipboard text read
//!
//! ## Contract
//!
//! - `Fn(_Arguments: Vec<Value>) -> Result<Value, String>`: reads clipboard
//!   text via `arboard` and returns it as a JSON string.
//! - `MUST` return `""` when the clipboard cannot be opened or holds no text
//!   (mechanism: `match` arm and `Default` on `Option<String>`).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored.
//! - Cannot distinguish an empty clipboard from a read failure or a non-text
//!   clipboard payload; all answer `""`.
//! - Always `Ok`, never `Err`.

/// Reads clipboard text, or `""` when the clipboard is unavailable.
pub async fn Fn(_Arguments: Vec<Value>) -> Result<Value, String> {
	Ok(super::ClipboardText::Read::Fn())
}

use serde_json::Value;
