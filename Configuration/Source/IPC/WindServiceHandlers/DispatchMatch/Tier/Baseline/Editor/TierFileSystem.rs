//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierFileSystem: compile-time baseline tier for raw file-system commands
// Split from TierModel so `TierModel=Node` does not route raw file I/O
// (open/read/write/delete/stat) to Cocoon, which has no disk provider.
/// Compile-time baseline tier for raw file-system commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierFileSystem") {

		Some(Value) => Value,

		None => "Mountain",
	};
