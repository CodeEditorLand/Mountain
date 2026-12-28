//! # LibraryMountain::Route::Dimension::Shell::As_Str: env spelling

/// Spelling used in env and logs.
pub fn Fn(Value:Enum) -> &'static str {

	match Value {
		Enum::Tauri => "Tauri",

		Enum::Browser => "Browser",

		Enum::Node => "Node",

		Enum::Electron => "Electron",
	}
}

use super::Enum::Enum;
