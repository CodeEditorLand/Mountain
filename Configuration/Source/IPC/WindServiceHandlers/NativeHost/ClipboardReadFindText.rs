//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardReadFindText: read find text from clipboard
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: handles wire method
//!   `nativeHost:readClipboardFindText`; returns the clipboard text as a JSON
//!   string, or `""` when the clipboard cannot be opened or read.
//! - `MUST` return `Ok`; failures yield an empty string, never `Err`
//!   (mechanism: `match` returning `Ok(json!(""))`).
//!
//! ## Limits
//!
//! - Reuses the general clipboard rather than macOS's separate find pasteboard.

use serde_json::{Value, json};

/// Returns the clipboard text, or an empty string on failure.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	match arboard::Clipboard::new() {
		Ok(mut Cb) => Ok(json!(M!(Cb.get_text() |> Default))),

		Err(_) => Ok(json!("")),
	}
}
