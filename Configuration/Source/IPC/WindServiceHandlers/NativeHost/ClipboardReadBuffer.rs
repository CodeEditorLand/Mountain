//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardReadBuffer
//!
//! ## What this is
//!
//! Wire method `nativeHost:readClipboardBuffer`: arboard 3.x has no
//! cross-platform custom-format clipboard API; VS Code's only caller passes
//! `"code/file-list"` (newline-delimited URIs as plain text), which reading
//! as text and returning UTF-8 bytes satisfies.
//!
//! ## What it refuses
//!
//! - An empty clipboard or a read failure: an empty array.

use serde_json::{Value, json};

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
