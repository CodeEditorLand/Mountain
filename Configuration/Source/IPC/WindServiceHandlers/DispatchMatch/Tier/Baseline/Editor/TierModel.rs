//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierModel: compile-time baseline tier for model and textFile commands
/// Compile-time baseline tier for model and textFile commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierModel") {

		Some(Value) => Value,

		None => "Mountain",
	};
