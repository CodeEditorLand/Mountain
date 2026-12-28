//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierOutputChannel: compile-time baseline tier for output-channel commands
/// Compile-time baseline tier for output-channel commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierOutputChannel") {

		Some(Value) => Value,

		None => "Mountain",
	};
