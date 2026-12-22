//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::ClipboardText: clipboard text helpers
//!
//! ## Contract
//!
//! - `Write(Arguments, Reason) -> Result<Value, String>`: writes argument 0 as
//!   clipboard text via `arboard` (using `""` when absent or not a string) and
//!   returns the `Store::Discard::Ack` for `Reason`.
//! - `Read() -> Value`: the clipboard text as a JSON string, or `""` when the
//!   clipboard cannot be opened or holds no text.
//! - `MUST NOT` return `Err`; clipboard failures are ignored and the ack /
//!   empty string is returned (mechanism: `match` arms).
//!
//! ## Limits
//!
//! - Does not report whether a write succeeded; extra arguments are ignored.
//! - Cannot distinguish an empty clipboard from a read failure or a non-text
//!   payload; all answer `""`.
//!
//! Because: the text and find-text clipboard handlers repeated the same
//! `arboard` open/read/write body; one owner keeps the failure policy in step.

use serde_json::{Value, json};

/// Writes argument 0 as clipboard text and acks `Reason`.
pub async fn Write(
	Arguments:Vec<Value>,

	Reason:&'static str,
) -> Result<Value, String> {

	let Text = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	match arboard::Clipboard::new() {
		Ok(mut Cb) => {
			let _ = Cb.set_text(Text);
		},

		Err(_) => {},
	}

	Store::Discard::Ack(Store::Discard::Reason::New(Reason))
}

/// Returns the clipboard text, or `""` when the clipboard is unavailable.
pub fn Read() -> Value {

	match arboard::Clipboard::new() {
		Ok(mut Cb) => json!(M!(Cb.get_text() |> Default)),

		Err(_) => json!(""),
	}
}
