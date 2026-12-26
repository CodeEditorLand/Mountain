//! # LibraryMountain::Route::Dimension::ExtensionHost::From_Str: env parsing

/// Parses the env spelling.
pub fn Fn(Text:&str) -> Option<Enum> {

	match Text {
		"ServerNode" => Some(Enum::ServerNode),

		"CocoonNode" => Some(Enum::CocoonNode),

		"CocoonInProcess" => Some(Enum::CocoonInProcess),

		"GroveWASM" => Some(Enum::GroveWASM),

		"WebWorker" => Some(Enum::WebWorker),

		"None" => Some(Enum::None),

		_ => None,
	}
}

use super::Enum::Enum;
