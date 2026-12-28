//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierWebSocket: compile-time baseline tier for WebSocket commands
/// Compile-time baseline tier for WebSocket commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierWebSocket") {

		Some(Value) => Value,

		None => "Disabled",
	};
