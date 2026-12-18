//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardWriteBuffer
//!
//! ## What this is
//!
//! Wire method `nativeHost:writeClipboardBuffer` with arguments
//! `[format: string, buffer: number[]]`: arboard 3.x has no custom-format
//! buffer API, so a buffer that decodes as UTF-8 (VS Code's only caller is
//! `"code/file-list"`, newline-delimited URIs) is written to the clipboard as
//! text.
//!
//! ## What it refuses
//!
//! - An empty buffer or bytes that are not UTF-8: dropped, `null` returned;
//!   clipboard failures: ignored.

use serde_json::Value;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let _Format = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	let Bytes:Vec<u8> = match Arguments.get(1).and_then(Value::as_array) {
		Some(Item) => {
			Item.iter()
				.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
				.collect()
		},

		None => Vec::new(),
	};

	if Bytes.is_empty() {
		return Ok(Value::Null);
	}

	if let Ok(Text) = String::from_utf8(Bytes) {
		if let Ok(mut Clipboard) = arboard::Clipboard::new() {
			let _ = Clipboard.set_text(Text);
		}
	}

	Ok(Value::Null)
}
