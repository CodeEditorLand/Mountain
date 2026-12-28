//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierNativeHost: compile-time baseline tier for native-host commands
/// Compile-time baseline tier for native-host commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierNativeHost") {

		Some(Value) => Value,

		None => "Mountain",
	};
