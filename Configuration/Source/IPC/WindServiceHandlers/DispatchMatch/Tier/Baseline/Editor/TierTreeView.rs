//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierTreeView: compile-time baseline tier for tree-view commands
/// Compile-time baseline tier for tree-view commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierTreeView") {

		Some(Value) => Value,

		None => "Mountain",
	};
