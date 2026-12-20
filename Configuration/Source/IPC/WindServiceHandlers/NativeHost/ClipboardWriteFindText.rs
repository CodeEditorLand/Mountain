//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardWriteFindText: clipboard find-text write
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

use serde_json::Value;

/// Writes argument 0 as clipboard text, returning `null`.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Text = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	match arboard::Clipboard::new() {
		Ok(mut Cb) => {
			let _ = Cb.set_text(Text);
		},

		Err(_) => {},
	}

	Store::Discard::Ack(Store::Discard::Reason::New(
		"NativeHost:ClipboardWriteFindText",
	))
}
