//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout: native keyboard layout channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `keyboardLayout:getKeyboardLayoutData` with `{ keyboardLayoutInfo: {
//!   model, layout, variant, options, rules }, keyboardMapping }` read from the
//!   platform's current input source, where `keyboardMapping` is the US-layout
//!   table in the shape the native keyboard mapper reads for the target OS
//!   (Windows entries carry `vkey`; macOS/Linux entries do not);
//!   - `keyboardLayout:setWaylandKeymapDefault` acks
//!     `KeyboardLayout:SetWaylandKeymapDefault` (yielding `null`; a no-op on
//!     platforms without a Wayland keymap);
//!   - unknown `keyboardLayout:*` commands return `None`.
//! - `Info_From(InputSource, Lang) -> Value`: pure mapping used by `Route` and
//!   the inline test: `com.apple.keylayout.<Name>` maps to `layout =
//!   <name>.to_lowercase()` with `model = "mac"`; otherwise `LANG`'s language
//!   part maps `en` → `us` and keeps other codes (`de`, `fr`, ...), with `model
//!   = "pc105"`; an empty input yields `us`.
//! - `MUST` read the macOS input source through `defaults read
//!   com.apple.HIToolbox AppleCurrentKeyboardLayoutInputSourceID` and fall back
//!   to `XKB_DEFAULT_LAYOUT` / `LANG` when that fails.
//!
//! ## Limits
//!
//! - `keyboardMapping` is always the US layout: non-US layouts get US labels
//!   and dispatch, the same fallback VS Code uses when the OS layout cannot be
//!   read. An empty mapping is NOT safe on Windows: `WindowsKeyboardMapper`
//!   drops every chord whose key code is absent from the mapping, which removes
//!   Ctrl+S/Ctrl+P/Ctrl+F/undo/redo from the keybinding resolver.
//! - Reads the macOS preference through the `defaults` command on each call (no
//!   caching); a failed or timed-out read falls back to `LANG`.

pub mod Info_From;

pub mod Read_InputSource;

pub mod Route;

#[cfg(test)]
mod Test {
	#[test]
	fn Info_From_Maps_Input_Source_And_Lang() {
		let Mac = Info_From("com.apple.keylayout.US", "en_US.UTF-8");

		assert_eq!(Mac["keyboardLayoutInfo"]["model"], json!("mac"));

		assert_eq!(Mac["keyboardLayoutInfo"]["layout"], json!("us"));

		assert_eq!(Mac["keyboardMapping"]["KeyS"]["value"], json!("s"));

		assert_eq!(Mac["keyboardMapping"]["KeyS"]["withShift"], json!("S"));

		assert!(Mac["keyboardMapping"].as_object().is_some_and(|Map| {
			Map.len() >= 53
				&& Map.contains_key("KeyP")

				&& Map.contains_key("Digit1")
		}));

		assert_eq!(
			Info_From("", "de_DE.UTF-8")["keyboardLayoutInfo"]["layout"],

			json!("de")
		);

		let Default = Info_From("", "");

		assert_eq!(Default["keyboardLayoutInfo"]["layout"], json!("us"));

		assert_eq!(Default["keyboardLayoutInfo"]["variant"], json!(""));
	}

	#[test]
	fn Mapping_For_Matches_Target_OS_Shape() {
		let Windows = Mapping_For("windows");

		assert_eq!(Windows["KeyS"]["value"], json!("s"));

		assert_eq!(Windows["KeyS"]["withShift"], json!("S"));

		assert_eq!(Windows["KeyS"]["vkey"], json!("VK_S"));

		assert_eq!(Windows["Digit1"]["withShift"], json!("!"));

		assert_eq!(Windows["Digit1"]["vkey"], json!("VK_1"));

		assert_eq!(Windows["Backquote"]["value"], json!("`"));

		assert_eq!(Windows["Backquote"]["vkey"], json!("VK_OEM_3"));

		for Target in ["macos", "linux"] {
			let Mapping = Mapping_For(Target);

			assert_eq!(Mapping["KeyS"]["value"], json!("s"));

			assert_eq!(Mapping["KeyS"]["withShift"], json!("S"));

			assert_eq!(Mapping["KeyP"]["value"], json!("p"));

			assert_eq!(Mapping["KeyF"]["value"], json!("f"));

			assert_eq!(Mapping["KeyZ"]["value"], json!("z"));

			assert!(Mapping["KeyS"].get("vkey").is_none());
		}
	}

	#[test]
	fn SetWaylandKeymapDefault_Acks_Null() {
		assert_eq!(
			Route("keyboardLayout:setWaylandKeymapDefault", &[])
				.expect("wayland arm")
				.unwrap(),

			Value::Null
		);
	}

	use serde_json::{Value, json};

	use super::{
		Info_From::{Fn as Info_From, Mapping_For},
		Read_InputSource::Fn as Read_InputSource,
		Route::Fn as Route,
	};
}
