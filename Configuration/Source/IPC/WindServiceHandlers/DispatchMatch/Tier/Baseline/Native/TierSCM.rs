//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierSCM: compile-time baseline tier for source-control commands
/// Compile-time baseline tier for source-control commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierSCM") {

		Some(Value) => Value,

		None => "Mountain",
	};
