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

	Ok(json!(crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Has_Content()))
}

use serde_json::{Value, json};
