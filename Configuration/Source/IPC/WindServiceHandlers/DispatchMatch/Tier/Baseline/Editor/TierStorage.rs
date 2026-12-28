//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierStorage: compile-time baseline tier for storage commands
/// Compile-time baseline tier for storage commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierStorage") {

		Some(Value) => Value,

		None => "Mountain",
	};
