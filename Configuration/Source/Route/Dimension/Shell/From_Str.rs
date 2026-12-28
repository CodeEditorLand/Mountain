//! # LibraryMountain::Route::Dimension::Shell::From_Str: env parsing

/// Parses the env spelling.
pub fn Fn(Text:&str) -> Option<Enum> {

	match Text {
		"Tauri" => Some(Enum::Tauri),

		"Browser" => Some(Enum::Browser),

		"Node" => Some(Enum::Node),

		"Electron" => Some(Enum::Electron),

		_ => None,
	}
}

use super::Enum::Enum;
