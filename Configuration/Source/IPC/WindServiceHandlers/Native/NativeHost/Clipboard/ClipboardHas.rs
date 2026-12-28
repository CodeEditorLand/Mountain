//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardHas: report clipboard presence
//!
//! ## Contract
//!
//! - `Fn(<Arguments>) -> Result<Value, String>`: handles wire method
//!   `nativeHost:hasClipboard`; reports whether the clipboard currently holds
//!   text or an image. On Windows it first probes the standard clipboard
//!   formats through `IsClipboardFormatAvailable` (`CF_TEXT`, `CF_BITMAP`,
//!   `CF_DIB`, `CF_UNICODETEXT`, `CF_HDROP`, `CF_DIBV5`); on every host it then
//!   falls back to `arboard` (`get_text` non-empty or `get_image`).
//! - `MUST` return `Ok`; the handler never produces `Err` (mechanism: constant
//!   `Ok` body and ignored clipboard errors).
//!
//! ## Limits
//!
//! - Cannot distinguish an empty clipboard from a clipboard that could not be
//!   opened: both report `false`.
//! - Only recognises text, image and file-drop formats; custom formats that
//!   neither `IsClipboardFormatAvailable` nor `arboard` understands report
//!   `false`.

/// Reports whether the clipboard holds text or an image.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(_Arguments:Vec<Value>) -> Result<Value, String> {

	#[cfg(target_os = "windows")]
	{
		#[link(name = "user32")]
		unsafe extern "system" {
			fn IsClipboardFormatAvailable(format:u32) -> i32;
		}

		// CF_TEXT=1, CF_BITMAP=2, CF_DIB=8, CF_UNICODETEXT=13, CF_HDROP=15,
		// CF_DIBV5=17.
		const Formats:[u32; 6] = [1, 2, 8, 13, 15, 17];

		let Available = unsafe {
			Formats
				.iter()
				.any(|Format| IsClipboardFormatAvailable(*Format) != 0)
		};

		if Available {
			return Ok(json!(true));
		}
	}

	match arboard::Clipboard::new() {
		Ok(mut Clipboard) => {
			let HasText =
				Clipboard.get_text().is_ok_and(|Text| !Text.is_empty());

			let HasImage = !HasText && Clipboard.get_image().is_ok();

			Ok(json!(HasText || HasImage))
		},

		Err(_) => Ok(json!(false)),
	}
}

use serde_json::{Value, json};
