//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierTasks: compile-time baseline tier for tasks commands
/// Compile-time baseline tier for tasks commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierTasks") {

		Some(Value) => Value,

		None => "Node",
	};
