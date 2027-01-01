//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardWriteBuffer: clipboard buffer write
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: decodes argument 1
//!   (`number[]`) into bytes and, when they form UTF-8, writes them to the
//!   clipboard as text via `arboard`; returns `null`.
//! - `MUST NOT` use argument 0 (`format`); it is read into `_Format` and
//!   discarded (mechanism: the binding is never read).
//! - Refuses an absent, non-array, or empty argument 1 when ... returns `null`
//!   before opening the clipboard (mechanism: early `return Ok(Value::Null)`).
//! - Refuses non-UTF-8 bytes or a clipboard open/write failure when ... returns
//!   `null` without an error (mechanism: `String::from_utf8` and ignored
//!   `set_text` result).
//!
//! ## Limits
//!
//! - Each numeric entry is truncated to `u8` (`as u8`); values above 255 lose
//!   their high bits.
//! - Does not preserve a custom clipboard format or report whether the write
//!   succeeded.
//! - Always returns `null` and never `Err`.

/// Writes a UTF-8 clipboard buffer as text, returning `null`.
pub async fn Fn(Arguments: Vec<Value>) -> Result<Value, String> {
	let _Format = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	let Bytes: Vec<u8> = match Arguments.get(1).and_then(Value::as_array) {
		Some(Item) => {
			Item.iter()
				.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
				.collect()
		},

		None => Vec::new(),
	};

	if Bytes.is_empty() {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"NativeHost:ClipboardWriteBuffer",
			),
		);
	}

	if let Ok(Text) = String::from_utf8(Bytes) {
		let _ = crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Write_Text(&Text);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:ClipboardWriteBuffer",
		),
	)
}

use serde_json::Value;
