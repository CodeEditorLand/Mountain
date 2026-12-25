//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout: native keyboard layout channel
//!
//! ## Contract
//!
//! - `Route(Command, Arguments) -> Option<Result<Value, String>>`: answers
//!   `keyboardLayout:getKeyboardLayoutData` with `{ keyboardLayoutInfo: {
//!   model, layout, variant, options, rules }, keyboardMapping: {} }` read from
//!   the platform's current input source;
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
//! - `keyboardMapping` is empty: Mountain does not translate key codes to
//!   characters; the renderer's keybinding resolver uses layout ids only.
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

		assert_eq!(Mac["keyboardMapping"], json!({}));

		assert_eq!(
			Info_From("", "de_DE.UTF-8")["keyboardLayoutInfo"]["layout"],
			json!("de")
		);

		let Default = Info_From("", "");

		assert_eq!(Default["keyboardLayoutInfo"]["layout"], json!("us"));

		assert_eq!(Default["keyboardLayoutInfo"]["variant"], json!(""));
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
		Info_From::Fn as Info_From,
		Read_InputSource::Fn as Read_InputSource,
		Route::Fn as Route,
	};
}
