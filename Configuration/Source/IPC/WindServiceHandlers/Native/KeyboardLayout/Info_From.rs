//! # LibraryMountain::IPC::WindServiceHandlers::Native::KeyboardLayout::Info_From::Fn: Info_From
//!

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

use serde_json::{Value, json};
