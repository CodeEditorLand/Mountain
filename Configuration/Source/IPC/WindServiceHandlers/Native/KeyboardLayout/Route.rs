//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout::Route::Fn: dispatches one `keyboardLayout:*` command, or `None` for an unknown command

/// Dispatches one `keyboardLayout:*` command, or `None` for an unknown command.
pub fn Fn(
	Command: &str,

	_Arguments: &[Value],
) -> Option<Result<Value, String>> {
	if Command == "keyboardLayout:setWaylandKeymapDefault" {
		// Wayland-only Electron-main setting: acknowledged as a no-op on
		// every other platform (macOS/Windows have no Wayland keymap).
		return Some(Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"KeyboardLayout:SetWaylandKeymapDefault",
			),
		));
	}

	if Command != "keyboardLayout:getKeyboardLayoutData" {
		return None;
	}

	let Lang = Hosted::Environment::Read::String("LANG").unwrap_or_default();

	Some(Ok(super::Info_From::Fn(&super::Read_InputSource::Fn(), &Lang)))
}

use serde_json::{Value, json};
