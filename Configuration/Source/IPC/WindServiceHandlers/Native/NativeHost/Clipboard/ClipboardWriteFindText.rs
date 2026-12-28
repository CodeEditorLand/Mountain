//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardWriteFindText: clipboard find-text write
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: writes argument 0 as
//!   clipboard text via `arboard`, using `""` when absent or not a string.
//! - Refuses a clipboard open or `set_text` failure when ... returns `null`
//!   without an error (mechanism: `match` arm and ignored `Result`).
//!
//! ## Limits
//!
//! - Does not report whether the write succeeded; always returns `null` and
//!   never `Err`.
//! - Ignores extra arguments.

/// Writes argument 0 as clipboard text, returning `null`.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	super::ClipboardText::Write::Fn(
		Arguments,

		"NativeHost:ClipboardWriteFindText",
	)
	.await
}

use serde_json::Value;
