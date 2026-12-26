//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardReadImage: clipboard image read
//!
//! ## Contract
//!
//! - `Fn(_Arguments: Vec<Value>) -> Result<Value, String>`: reads the clipboard
//!   image (RGBA8) via `arboard`, re-encodes it as PNG with
//!   `super::ClipboardPNG::Fn::Fn`, and returns the PNG bytes as a JSON array
//!   of `u8` (Wind deserialises as `new Uint8Array(arr)`).
//! - `MUST` return a JSON array; `MUST NOT` return an error value for a
//!   clipboard or encoding failure.
//! - Refuses an absent image, a clipboard open/read failure, or an empty
//!   encoder result when ... returns `[]` (mechanism: `match` arms and
//!   `PNG.is_empty()` check).
//!
//! ## Limits
//!
//! - `_Arguments` is ignored; no argument selects an image format or size.
//! - Failure reasons are not reported; an empty clipboard and an encoder
//!   failure both answer `[]`.
//! - Does not inspect image metadata beyond width, height and RGBA bytes.
//!
//! Because: a zero-length PNG is not valid, so `[]` signals "no image" to the
//! renderer.

/// Reads the clipboard image as PNG bytes, or `[]` when unavailable.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	match arboard::Clipboard::new() {
		Ok(mut Clipboard) => {
			match Clipboard.get_image() {
				Ok(Image) => {
					let PNG = super::ClipboardPNG::Fn::Fn(
						Image.width,

						Image.height,

						&Image.bytes,
					);

					match PNG.is_empty() {
						true => Ok(json!([])),

						false => Ok(json!(PNG)),
					}
				},

				Err(_) => Ok(json!([])),
			}
		},

		Err(_) => Ok(json!([])),
	}
}

use serde_json::{Value, json};
