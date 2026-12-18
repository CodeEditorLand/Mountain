//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardWriteImage
//!
//! ## What this is
//!
//! Wire method `nativeHost:writeImage(data)`: decodes the PNG bytes in the
//! payload (a JSON array of `u8` or an object carrying a `buffer` array) to
//! RGBA8 via `ClipboardPng::Decode` and sets the clipboard image through
//! `arboard`.
//!
//! ## Why it exists
//!
//! The workbench's `ClipboardService.writeImage` (copy image in chat, copy
//! rendered image) calls this atom; without it copying an image did nothing.
//!
//! ## What it refuses
//!
//! - An empty payload or a PNG shape `Decode` does not support (bit depth ≠ 8,
//!   interlaced, palette): dropped and `null` returned, never a corrupt
//!   clipboard image.

use std::borrow::Cow;

use serde_json::Value;

/// The byte array in the first argument: a bare array or `{ buffer: array }`.
fn Bytes_From_Args(Arguments:&[Value]) -> Vec<u8> {
	let Collect = |Items:&Vec<Value>| -> Vec<u8> {
		Items
			.iter()
			.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
			.collect()
	};

	match Arguments.first() {
		Some(Value::Array(Items)) => Collect(Items),

		Some(Value::Object(Map)) => {
			match Map.get("buffer") {
				Some(Value::Array(Items)) => Collect(Items),

				_ => Vec::new(),
			}
		},

		_ => Vec::new(),
	}
}

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Bytes = Bytes_From_Args(&Arguments);

	if Bytes.is_empty() {
		return Ok(Value::Null);
	}

	if let Some((Width, Height, Rgba)) = super::ClipboardPng::Decode(&Bytes) {
		if let Ok(mut Clipboard) = arboard::Clipboard::new() {
			let _ = Clipboard.set_image(arboard::ImageData {
				width:Width,

				height:Height,

				bytes:Cow::Owned(Rgba),
			});
		}
	}

	Ok(Value::Null)
}
