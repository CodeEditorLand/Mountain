//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardText::Read::Fn: Read

/// Returns the clipboard text, or `""` when the clipboard is unavailable.
pub fn Fn() -> Value {

	json!(crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Read_Text_Or_Empty())
}

use serde_json::{Value, json};
