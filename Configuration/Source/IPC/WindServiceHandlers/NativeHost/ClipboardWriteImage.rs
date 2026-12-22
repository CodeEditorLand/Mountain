//! # LibraryMountain::IPC::WindServiceHandlers::NativeHost::ClipboardWriteImage: clipboard image write
//!
//! ## Contract
//!
//! - `Fn(Arguments: Vec<Value>) -> Result<Value, String>`: extracts PNG bytes
//!   from argument 0 (a bare `number[]` or an object with a `buffer` array),
//!   decodes them to RGBA8 with `super::ClipboardPNG::Decode`, and sets the
//!   clipboard image via `arboard`; returns `null`.
//! - `MUST` leave the clipboard untouched when argument 0 yields no bytes or
//!   `Decode` returns `None` (mechanism: early `return Ok(Value::Null)` and `if
//!   let Some(...)` guard).
//! - Refuses an absent payload, a non-array/non-object argument 0, or a PNG
//!   shape `Decode` does not support (bit depth other than 8, interlaced,
//!   palette) when ... returns `null` without setting an image.
//! - Refuses a clipboard open or `set_image` failure when ... returns `null`
//!   without an error (mechanism: ignored `Result`).
//!
//! ## Limits
//!
//! - Each numeric entry is truncated to `u8` (`as u8`).
//! - Does not report whether the image was written; always returns `null` and
//!   never `Err`.
//! - Only 8-bit non-interlaced grey, RGB and RGBA PNGs decode.
//!
//! Implementation detail: `Bytes_From_Args` is a private helper used only by
//! `Fn`.

use std::borrow::Cow;

use serde_json::Value;

/// The byte array in the first argument: a bare array or `{ buffer: array }`.
fn Bytes_From_Args(Arguments:&[Value]) -> Vec<u8> {

	let Collect = |Item:&Vec<Value>| -> Vec<u8> {
		Item.iter()
			.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
			.collect()
	};

	match Arguments.first() {
		Some(Value::Array(Item)) => Collect(Item),

		Some(Value::Object(Map)) => {
			match Map.get("buffer") {
				Some(Value::Array(Item)) => Collect(Item),

				_ => Vec::new(),
			}
		},

		_ => Vec::new(),
	}
}

/// Decodes the PNG payload and writes it to the clipboard as an image.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Bytes = Bytes_From_Args(&Arguments);

	if Bytes.is_empty() {
		return Store::Discard::Ack(Store::Discard::Reason::New(
			"NativeHost:ClipboardWriteImage",
		));
	}

	if let Some((Width, Height, Rgba)) = super::ClipboardPNG::Decode(&Bytes) {
		if let Ok(mut Clipboard) = arboard::Clipboard::new() {
			let _ = Clipboard.set_image(arboard::ImageData {
				bytes:Cow::Owned(Rgba),

				height:Height,

				width:Width,
			});
		}
	}

	Store::Discard::Ack(Store::Discard::Reason::New(
		"NativeHost:ClipboardWriteImage",
	))
}
