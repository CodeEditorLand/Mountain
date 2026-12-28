//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierEncryption: compile-time baseline tier for encryption commands
/// Compile-time baseline tier for encryption commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierEncryption") {

		Some(Value) => Value,

		None => "Mountain",
	};
