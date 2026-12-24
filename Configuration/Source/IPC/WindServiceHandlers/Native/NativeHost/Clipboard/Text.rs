//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Text: clipboard text and find-text handlers
//!
//! Router for the clipboard text and find-text handlers; each child owns one
//! handler or helper.

/// Shared `arboard` clipboard text read/write helpers.
#[path = "ClipboardText.rs"]
pub mod ClipboardText;

#[path = "ClipboardReadText.rs"]
pub mod ClipboardReadText;

#[path = "ClipboardReadFindText.rs"]
pub mod ClipboardReadFindText;

#[path = "ClipboardWriteText.rs"]
pub mod ClipboardWriteText;

#[path = "ClipboardWriteFindText.rs"]
pub mod ClipboardWriteFindText;

#[path = "ClipboardTriggerPaste.rs"]
pub mod ClipboardTriggerPaste;
