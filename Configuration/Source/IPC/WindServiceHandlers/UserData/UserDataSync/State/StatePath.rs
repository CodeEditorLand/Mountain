//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::StatePath: the state record path

/// The state record path.
pub fn Fn() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("sync")
		.join("state.json")
}
