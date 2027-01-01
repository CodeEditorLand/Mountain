//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout::Info_From::Fn: Info_From
//!
//! ## Contract
//!
//! - `Fn(InputSource, Lang) -> Value`: maps a macOS input source id or a `LANG`
//!   value onto `{ keyboardLayoutInfo, keyboardMapping }`.
//! - `Mapping_For(Target) -> Value`: returns the US-layout `keyboardMapping` in
//!   the shape VS Code's native keyboard mapper reads for `Target`
//!   (`"windows"`, `"macos"` or `"linux"`): every layout-dependent key code
//!   (letters, digits, punctuation, space, numpad operators) maps to `{ value,
//!   withShift, withAltGr, withShiftAltGr }`, plus `vkey` on Windows. Without
//!   these entries `WindowsKeyboardMapper._resolveChord` drops every chord
//!   whose key code is not in `_keyCodeExists`, which silently removes Ctrl+S /
//!   Ctrl+P / Ctrl+F / undo / redo from the workbench keybinding resolver.
//!
//! ## Limits
//!
//! - Always reports the US layout for the mapping; non-US layouts get US labels
//!   and dispatch (the same fallback VS Code uses when the OS layout cannot be
//!   read). `withAltGr`/`withShiftAltGr` are empty (no AltGr layer in the US
//!   layout).

/// One US-layout key: (DOM code, value, withShift, Windows vkey name).
const US_KEYS:&[(&str, &str, &str, &str)] = &[
	("KeyA", "a", "A", "VK_A"),

	("KeyB", "b", "B", "VK_B"),

	("KeyC", "c", "C", "VK_C"),

	("KeyD", "d", "D", "VK_D"),

	("KeyE", "e", "E", "VK_E"),

	("KeyF", "f", "F", "VK_F"),

	("KeyG", "g", "G", "VK_G"),

	("KeyH", "h", "H", "VK_H"),

	("KeyI", "i", "I", "VK_I"),

	("KeyJ", "j", "J", "VK_J"),

	("KeyK", "k", "K", "VK_K"),

	("KeyL", "l", "L", "VK_L"),

	("KeyM", "m", "M", "VK_M"),

	("KeyN", "n", "N", "VK_N"),

	("KeyO", "o", "O", "VK_O"),

	("KeyP", "p", "P", "VK_P"),

	("KeyQ", "q", "Q", "VK_Q"),

	("KeyR", "r", "R", "VK_R"),

	("KeyS", "s", "S", "VK_S"),

	("KeyT", "t", "T", "VK_T"),

	("KeyU", "u", "U", "VK_U"),

	("KeyV", "v", "V", "VK_V"),

	("KeyW", "w", "W", "VK_W"),

	("KeyX", "x", "X", "VK_X"),

	("KeyY", "y", "Y", "VK_Y"),

	("KeyZ", "z", "Z", "VK_Z"),

	("Digit1", "1", "!", "VK_1"),

	("Digit2", "2", "@", "VK_2"),

	("Digit3", "3", "#", "VK_3"),

	("Digit4", "4", "$", "VK_4"),

	("Digit5", "5", "%", "VK_5"),

	("Digit6", "6", "^", "VK_6"),

	("Digit7", "7", "&", "VK_7"),

	("Digit8", "8", "*", "VK_8"),

	("Digit9", "9", "(", "VK_9"),

	("Digit0", "0", ")", "VK_0"),

	("Space", " ", " ", "VK_SPACE"),

	("Minus", "-", "_", "VK_OEM_MINUS"),

	("Equal", "=", "+", "VK_OEM_PLUS"),

	("BracketLeft", "[", "{", "VK_OEM_4"),

	("BracketRight", "]", "}", "VK_OEM_6"),

	("Backslash", "\\", "|", "VK_OEM_5"),

	("Semicolon", ";", ":", "VK_OEM_1"),

	("Quote", "'", "\"", "VK_OEM_7"),

	("Backquote", "`", "~", "VK_OEM_3"),

	("Comma", ",", "<", "VK_OEM_COMMA"),

	("Period", ".", ">", "VK_OEM_PERIOD"),

	("Slash", "/", "?", "VK_OEM_2"),

	("IntlBackslash", "\\", "|", "VK_OEM_102"),

	("NumpadDivide", "/", "/", "VK_DIVIDE"),

	("NumpadMultiply", "*", "*", "VK_MULTIPLY"),

	("NumpadSubtract", "-", "-", "VK_SUBTRACT"),

	("NumpadAdd", "+", "+", "VK_ADD"),
];

/// US-layout keyboard mapping in the shape the native keyboard mapper reads
/// for `Target` (`"windows"` includes `vkey`, `"macos"`/`"linux"` do not).
pub fn Mapping_For(Target:&str) -> Value {

	let Include_Vkey = Target == "windows";

	let mut Mapping = serde_json::Map::new();

	for (Code, Value, Shift, Vkey) in US_KEYS {
		let mut Entry = serde_json::Map::new();

		Entry.insert("value".to_string(), json!(Value));

		Entry.insert("withShift".to_string(), json!(Shift));

		Entry.insert("withAltGr".to_string(), json!(""));

		Entry.insert("withShiftAltGr".to_string(), json!(""));

		if Include_Vkey {
			Entry.insert("vkey".to_string(), json!(Vkey));
		}

		Mapping.insert((*Code).to_string(), Value::Object(Entry));
	}

	Value::Object(Mapping)
}

/// Maps a macOS input source id or a `LANG` value onto layout info.
pub fn Fn(InputSource:&str, Lang:&str) -> Value {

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

		let Model =
			if Hosted::Platform::Is_MacOS::Const { "mac" } else { "pc105" };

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
		"keyboardMapping": Mapping_For((if Hosted::Platform::Is_Windows::Const {
		"windows"
	} else if Hosted::Platform::Is_MacOS::Const {
		"macos"
	} else {
		"linux"
	})),
	})
}

use serde_json::{Value, json};
