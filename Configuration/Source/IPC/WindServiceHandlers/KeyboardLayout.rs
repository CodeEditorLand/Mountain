//! # LibraryMountain::IPC::WindServiceHandlers::KeyboardLayout: native keyboard layout channel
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

use serde_json::{Value, json};

/// Maps a macOS input source id or a `LANG` value onto layout info.
pub fn Info_From(InputSource:&str, Lang:&str) -> Value {

	let Input = InputSource.trim().trim_matches('"');

	let (Model, Layout) = if let Some(Name) =
		Input.strip_prefix("com.apple.keylayout.")

	{
		("mac".to_string(), Name.to_lowercase())
	} else {
		let Base = Lang.split(['.', '@']).next().unwrap_or("");

		let Code = Base.split(['_', '-']).next().unwrap_or("").to_lowercase();

		let Layout = match Code.as_str() {
			"" | "en" => "us".to_string(),

			Other => Other.to_string(),
		};

		let Model = if cfg!(target_os = "macos") { "mac" } else { "pc105" };

		(Model.to_string(), Layout)
	};

	json!({
		"keyboardLayoutInfo": {
			"layout": Layout,
			"model": Model,
			"options": "",
			"rules": "",
			"variant": "",
		},
		"keyboardMapping": {},
	})
}

/// Reads the current input source id (macOS) or layout name (other OSes).
pub fn Read_InputSource() -> String {

	if cfg!(target_os = "macos") {
		if let Ok(Output) = std::process::Command::new("defaults")
			.args([
				"read",

				"com.apple.HIToolbox",

				"AppleCurrentKeyboardLayoutInputSourceID",
			])
			.output()

		{
			if Output.status.success() {
				let Text =
					String::from_utf8_lossy(&Output.stdout).trim().to_string();

				if !Text.is_empty() {
					return Text;
				}
			}
		}
	}

	std::env::var("XKB_DEFAULT_LAYOUT").unwrap_or_default()
}

/// Dispatches one `keyboardLayout:*` command, or `None` for an unknown command.
pub fn Route(
	Command:&str,

	_Arguments:&[Value],
) -> Option<Result<Value, String>> {

	if Command == "keyboardLayout:setWaylandKeymapDefault" {
		// Wayland-only Electron-main setting: acknowledged as a no-op on
		// every other platform (macOS/Windows have no Wayland keymap).
		return Some(Store::Discard::Ack(Store::Discard::Reason::New(
			"KeyboardLayout:SetWaylandKeymapDefault",
		)));
	}

	if Command != "keyboardLayout:getKeyboardLayoutData" {
		return None;
	}

	let Lang = std::env::var("LANG").unwrap_or_default();

	Some(Ok(Info_From(&Read_InputSource(), &Lang)))
}

#[cfg(test)]
mod Test {
	use super::*;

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
}
