//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Images: clipboard image handlers and PNG helpers
//!
//! Router for the clipboard image handlers and PNG helpers; each child owns
//! one handler or helper.

/// PNG encode/decode helpers for clipboard images.
#[path = "ClipboardPNG.rs"]
pub mod ClipboardPNG;

#[path = "ClipboardReadImage.rs"]
pub mod ClipboardReadImage;

/// Clipboard image write (PNG decode to RGBA8, arboard set_image).
#[path = "ClipboardWriteImage.rs"]
pub mod ClipboardWriteImage;
