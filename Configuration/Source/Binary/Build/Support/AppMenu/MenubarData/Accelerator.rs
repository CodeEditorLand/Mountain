//! # LibraryMountain::Binary::Build::Support::AppMenu::MenubarData::Accelerator: Electron accelerator to Tauri syntax
//!
//! ## Contract
//!
//! - `Fn(Binding) -> Option<String>`: translates an upstream `IMenubarKeybinding`
//!   whose label is an Electron menu accelerator
//!   (`ElectronAcceleratorLabelProvider`, `vs/base/common/keybindingLabels.ts`)
//!   into Tauri's `muda` accelerator syntax.
//! - Electron modifiers map one to one: `Ctrl`/`Control` -> `Ctrl`,
//!   `Alt`/`Option` -> `Alt`, `Shift` -> `Shift`, `Cmd`/`Command`/`Super`/`Meta`
//!   -> `Cmd`, `CommandOrControl`/`CmdOrCtrl` -> `CmdOrCtrl`; tokens are
//!   case-insensitive. Electron key names (`Up`, `Down`, `PageUp`, `F1`, single
//!   characters, punctuation) pass through when `muda` recognizes them; `Return`
//!   maps to `Enter`.
//! - Returns `None` for a non-native binding, an empty label, an unknown
//!   modifier, an empty key or a key `muda` cannot parse; `Label::Menu` then
//!   shows the label with the upstream non-native `[binding]` suffix instead of
//!   silently losing the shortcut.
//! - `MUST` keep `+` as the key when the label ends with `+` (`Ctrl++`).
//!
//! ## Limits
//!
//! - Translation is static; it does not validate the accelerator against the
//!   OS keyboard layout, `muda` itself drops an accelerator it cannot parse.
//! - A chord or modifier-only binding never reaches this function; upstream labels
//!   those `isNative: false`.

/// Translates one keybinding row into a Tauri accelerator string.
pub fn Fn(Binding:&MenubarKeybinding) -> Option<String> {

	if !Binding.Is_Native {
		return None;
	}

	let Text = Binding.Label.trim();

	if Text.is_empty() {
		return None;
	}

	let (Modifiers_Text, Key_Text) = Split(Text);

	let Key = Normalize_Key(Key_Text)?;

	let mut Tokens:Vec<String> = Vec::new();

	if !Modifiers_Text.trim().is_empty() {
		for Token in Modifiers_Text.split('+') {
			Tokens.push(Normalize_Modifier(Token.trim())?);
		}
	}

	Tokens.push(Key);

	Some(Tokens.join("+"))
}

/// Splits an accelerator into the modifier text and the key text.
fn Split(Text:&str) -> (&str, &str) {

	match Text.rfind('+') {
		Some(Position) => {
			let Key = &Text[Position + 1..];

			if Key.trim().is_empty() {
				(Text[..Position].trim_end_matches('+'), "+")
			} else {
				(&Text[..Position], Key.trim())
			}
		},

		None => ("", Text),
	}
}

/// Maps one Electron modifier token to the `muda` spelling.
fn Normalize_Modifier(Token:&str) -> Option<String> {

	match Token.to_uppercase().as_str() {
		"CTRL" | "CONTROL" => Some(String::from("Ctrl")),

		"ALT" | "OPTION" => Some(String::from("Alt")),

		"SHIFT" => Some(String::from("Shift")),

		"CMD" | "COMMAND" | "SUPER" | "META" | "WIN" => Some(String::from("Cmd")),

		"COMMANDORCONTROL" | "COMMANDORCTRL" | "CMDORCTRL" | "CMDORCONTROL" => {
			Some(String::from("CmdOrCtrl"))
		},

		_ => None,
	}
}

/// Accepts the Electron key names `muda` parses; returns the `muda` spelling.
fn Normalize_Key(Token:&str) -> Option<String> {

	let Token = Token.trim();

	if Token.is_empty() {
		return None;
	}

	let Upper = Token.to_uppercase();

	const NAMED:&[&str] = &[
		"BACKQUOTE",

		"BACKSLASH",

		"BRACKETLEFT",

		"BRACKETRIGHT",

		"COMMA",

		"EQUAL",

		"MINUS",

		"PERIOD",

		"QUOTE",

		"SEMICOLON",

		"SLASH",

		"BACKSPACE",

		"CAPSLOCK",

		"ENTER",

		"SPACE",

		"TAB",

		"DELETE",

		"END",

		"HELP",

		"HOME",

		"INSERT",

		"PAGEDOWN",

		"PAGEUP",

		"ARROWDOWN",

		"ARROWLEFT",

		"ARROWRIGHT",

		"ARROWUP",

		"UP",

		"DOWN",

		"LEFT",

		"RIGHT",

		"ESCAPE",

		"ESC",

		"PAUSE",

		"PRINTSCREEN",

		"SCROLLLOCK",

		"NUMLOCK",

		"NUMPADENTER",

		"NUMPADADD",

		"NUMPADSUBTRACT",

		"NUMPADMULTIPLY",

		"NUMPADDIVIDE",

		"NUMPADDECIMAL",
	];

	if NAMED.contains(&Upper.as_str()) {
		return Some(Token.to_owned());
	}

	if Upper == "RETURN" {
		return Some(String::from("Enter"));
	}

	if let Some(Digits) = Upper.strip_prefix('F') {
		if !Digits.is_empty() && Digits.chars().all(|Each| Each.is_ascii_digit()) {
			if let Ok(Number) = Digits.parse::<u32>() {
				if (1..=24).contains(&Number) {
					return Some(Token.to_owned());
				}
			}
		}

		return None;
	}

	let mut Chars = Token.chars();

	let First = Chars.next()?;

	if Chars.next().is_none() && First.is_ascii_graphic() {
		return Some(Token.to_owned());
	}

	None
}

use super::MenubarKeybinding;
