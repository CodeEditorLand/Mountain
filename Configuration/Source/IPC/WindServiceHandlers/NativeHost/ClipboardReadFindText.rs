//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardReadFindText
//!
//! ## What this is
//!
//! Wire method `nativeHost:readClipboardFindText`: macOS has a separate find
//! pasteboard, but this reuses the general clipboard for parity with VS Code
//! on Linux/Windows.
//!
//! ## What it refuses
//!
//! - Clipboard failures: returns `""`.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	match arboard::Clipboard::new() {
		Ok(mut Cb) => Ok(json!(M!(Cb.get_text() |> Default))),

		Err(_) => Ok(json!("")),
	}
}
