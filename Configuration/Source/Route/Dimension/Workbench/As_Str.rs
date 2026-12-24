//! # LibraryMountain::Route::Dimension::Workbench::As_Str: env spelling

use super::Enum::Enum;

/// Spelling used in env and logs.
pub fn Fn(Value:Enum) -> &'static str {
	match Value {
		Enum::Server => "Server",

		Enum::Static => "Static",

		Enum::Bundled => "Bundled",

		Enum::Sky => "Sky",

		Enum::Embedded => "Embedded",

		Enum::RemoteWeb => "RemoteWeb",

		Enum::Desktop => "Desktop",

		Enum::None => "None",
	}
}
