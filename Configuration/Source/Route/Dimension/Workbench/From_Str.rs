//! # LibraryMountain::Route::Dimension::Workbench::From_Str: env parsing

/// Parses the env spelling.
pub fn Fn(Text:&str) -> Option<Enum> {

	match Text {
		"Server" => Some(Enum::Server),

		"Static" => Some(Enum::Static),

		"Bundled" => Some(Enum::Bundled),

		"Sky" => Some(Enum::Sky),

		"Embedded" => Some(Enum::Embedded),

		"RemoteWeb" => Some(Enum::RemoteWeb),

		"Desktop" => Some(Enum::Desktop),

		"None" => Some(Enum::None),

		_ => None,
	}
}

use super::Enum::Enum;
