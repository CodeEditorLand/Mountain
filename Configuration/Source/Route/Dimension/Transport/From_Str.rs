//! # LibraryMountain::Route::Dimension::Transport::From_Str: env parsing

/// Parses the env spelling.
pub fn Fn(Text:&str) -> Option<Enum> {

	match Text {
		"ServerWS" => Some(Enum::ServerWS),

		"TauriIPC" => Some(Enum::TauriIPC),

		"TauriChannel" => Some(Enum::TauriChannel),

		"TauriEvents" => Some(Enum::TauriEvents),

		"WebSocketDirect" => Some(Enum::WebSocketDirect),

		"VineGRPC" => Some(Enum::VineGRPC),

		"VineGRPCWeb" => Some(Enum::VineGRPCWeb),

		"ElectronIPC" => Some(Enum::ElectronIPC),

		"None" => Some(Enum::None),

		_ => None,
	}
}

use super::Enum::Enum;
