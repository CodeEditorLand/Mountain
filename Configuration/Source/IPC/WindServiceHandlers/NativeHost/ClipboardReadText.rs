//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardReadText
//!
//! ## What this is
//!
//! Wire method `nativeHost:readClipboardText`: reads clipboard text via
//! `arboard`.
//!
//! ## What it refuses
//!
//! - Clipboard or read failures: returns `""`.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	match arboard::Clipboard::new() {
		Ok(mut Cb) => Ok(json!(M!(Cb.get_text() |> Default))),

		Err(_) => Ok(json!("")),
	}
}
