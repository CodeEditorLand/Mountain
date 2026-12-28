//! # LibraryMountain::Route::Dimension::Transport::From_Str: env parsing

/// Parses the env spelling.
pub fn Fn(Text:&str) -> Option<Enum> {

	match Text {
		"ServerWS" => Some(Enum::ServerWS),

		"TauriIPC" => Some(Enum::TauriIPC),

		"TauriChannel" => Some(Enum::TauriChannel),

		"TauriEvents" => Some(Enum::TauriEvents),

		"WebSocketDirect" => Some(Enum::WebSocketDirect),

		"VinegRPC" => Some(Enum::VinegRPC),

		"VinegRPCWeb" => Some(Enum::VinegRPCWeb),

		"ElectronIPC" => Some(Enum::ElectronIPC),

		"None" => Some(Enum::None),

		_ => None,
	}
}

use super::Enum::Enum;
