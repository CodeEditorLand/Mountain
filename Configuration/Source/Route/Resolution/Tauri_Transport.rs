//! # LibraryMountain::Route::Resolution::Tauri_Transport: Tauri-framed transport predicate

/// Whether `Value` is a Tauri-framed renderer transport (`TauriIPC`,
/// `TauriChannel`, `TauriEvents` or `VinegRPC`). `VinegRPCWeb` is not in this
/// set: it is also valid for `Shell=Browser` and is checked separately.
pub(super) fn Fn(Value:Transport::Enum::DimensionTransportEnum) -> bool {

	matches!(
		Value,

		Transport::Enum::DimensionTransportEnum::TauriIPC
			| Transport::Enum::DimensionTransportEnum::TauriChannel
			| Transport::Enum::DimensionTransportEnum::TauriEvents
			| Transport::Enum::DimensionTransportEnum::VinegRPC
	)
}

use crate::Route::Dimension::Transport;
