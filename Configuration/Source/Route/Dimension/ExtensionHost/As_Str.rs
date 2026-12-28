//! # LibraryMountain::Route::Dimension::ExtensionHost::As_Str: env spelling

/// Spelling used in env and logs.
pub fn Fn(Value:Enum) -> &'static str {

	match Value {
		Enum::ServerNode => "ServerNode",

		Enum::CocoonNode => "CocoonNode",

		Enum::CocoonInProcess => "CocoonInProcess",

		Enum::GroveWASM => "GroveWASM",

		Enum::WebWorker => "WebWorker",

		Enum::None => "None",
	}
}

use super::Enum::Enum;
