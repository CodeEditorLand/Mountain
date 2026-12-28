//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierDebug: compile-time baseline tier for debug commands
/// Compile-time baseline tier for debug commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierDebug") {

		Some(Value) => Value,

		None => "Mountain",
	};
