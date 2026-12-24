//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::General: general clipboard handlers
//!
//! Router for the general clipboard handlers; each child owns one handler.

#[path = "ClipboardHas.rs"]
pub mod ClipboardHas;

#[path = "ClipboardReadBuffer.rs"]
pub mod ClipboardReadBuffer;

#[path = "ClipboardWriteBuffer.rs"]
pub mod ClipboardWriteBuffer;
