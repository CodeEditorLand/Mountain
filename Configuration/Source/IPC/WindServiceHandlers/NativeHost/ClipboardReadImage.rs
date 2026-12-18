//! # Mountain::IPC::WindServiceHandlers::NativeHost::ClipboardReadImage
//!
//! ## What this is
//!
//! Wire method `nativeHost:readImage`: reads the clipboard image (RGBA8) via
//! `arboard` and re-encodes it as PNG bytes in a JSON array of `u8` that Wind
//! deserialises as `new Uint8Array(arr)`.
//!
//! ## What it refuses
//!
//! - No image on the clipboard, a clipboard error or an encoding failure:
//!   returns `[]`.

use serde_json::{Value, json};

pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {
	match arboard::Clipboard::new() {
		Ok(mut Clipboard) => {
			match Clipboard.get_image() {
				Ok(Image) => {
					let Png = super::ClipboardPng::Fn(
						Image.width,
						Image.height,
						&Image.bytes,
					);

					match Png.is_empty() {
						true => Ok(json!([])),

						false => Ok(json!(Png)),
					}
				},

				Err(_) => Ok(json!([])),
			}
		},

		Err(_) => Ok(json!([])),
	}
}
