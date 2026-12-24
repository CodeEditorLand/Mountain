//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardText::Read::Fn: Read
//!

/// Returns the clipboard text, or `""` when the clipboard is unavailable.
pub fn Fn() -> Value {
	match arboard::Clipboard::new() {
		Ok(mut Cb) => json!(M!(Cb.get_text() |> Default)),

		Err(_) => json!(""),
	}
}

use serde_json::{Value, json};
