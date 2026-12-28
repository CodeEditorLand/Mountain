//! # LibraryMountain::Route::Dimension::Transport::As_Str: env spelling

/// Spelling used in env and logs.
pub fn Fn(Value:Enum) -> &'static str {

	match Value {
		Enum::ServerWS => "ServerWS",

		Enum::TauriIPC => "TauriIPC",

		Enum::TauriChannel => "TauriChannel",

		Enum::TauriEvents => "TauriEvents",

		Enum::WebSocketDirect => "WebSocketDirect",

		Enum::VinegRPC => "VinegRPC",

		Enum::VinegRPCWeb => "VinegRPCWeb",

		Enum::ElectronIPC => "ElectronIPC",

		Enum::None => "None",
	}
}

use super::Enum::Enum;
