//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardWriteImage: clipboard image write
//!
//! ## Contract
//!
//! - `Fn::Fn(Arguments: Vec<Value>) -> Result<Value, String>`: extracts PNG
//!   bytes from argument 0 (a bare `number[]` or an object with a `buffer`
//!   array), decodes them to RGBA8 with
//!   `super::super::ClipboardPNG::Decode::Fn`, and sets the clipboard image via
//!   `arboard`; returns `null`.
//! - `MUST` leave the clipboard untouched when argument 0 yields no bytes or
//!   `Decode::Fn` returns `None` (mechanism: early `return Ok(Value::Null)` and
//!   `if let Some(...)` guard).
//! - Refuses an absent payload, a non-array/non-object argument 0, or a PNG
//!   shape `Decode::Fn` does not support (bit depth other than 8, interlaced,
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
//! Implementation detail: `Bytes_From_Args::Fn` is a private helper used only
//! by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ClipboardWriteImage/Bytes_From_Args.rs"]
pub mod Bytes_From_Args;

#[path = "ClipboardWriteImage/Fn.rs"]
pub mod Fn;
