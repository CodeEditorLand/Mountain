//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierAuth: compile-time baseline tier for auth commands
/// Compile-time baseline tier for auth commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierAuth") {

		Some(Value) => Value,

		None => "Node",
	};
