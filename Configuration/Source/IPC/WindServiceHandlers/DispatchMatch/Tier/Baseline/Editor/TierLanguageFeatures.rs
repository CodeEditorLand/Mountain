//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::TierLanguageFeatures: compile-time baseline tier for language-feature commands
/// Compile-time baseline tier for language-feature commands.
pub(in crate::IPC::WindServiceHandlers::DispatchMatch) const Const:&str =
	match option_env!("TierLanguageFeatures") {

		Some(Value) => Value,

		None => "Mountain",
	};
