//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierSearch: compile-time baseline tier for search commands
/// Compile-time baseline tier for search commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierSearch") {

		Some(Value) => Value,

		None => "Mountain",
	};
