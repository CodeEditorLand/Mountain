//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierTerminal: compile-time baseline tier for terminal commands
/// Compile-time baseline tier for terminal commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierTerminal") {

		Some(Value) => Value,

		None => "Mountain",
	};
