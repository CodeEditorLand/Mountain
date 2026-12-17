//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardWriteFindText
//!
//! ## What this is
//!
//! Wire method `nativeHost:writeClipboardFindText`: writes the first argument
//! as text to the clipboard via `arboard`.
//!
//! ## What it refuses
//!
//! - Clipboard failures: ignored; always returns `null`.

use serde_json::Value;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Text = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	match arboard::Clipboard::new() {
		Ok(mut Cb) => {
			let _ = Cb.set_text(Text);
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}
