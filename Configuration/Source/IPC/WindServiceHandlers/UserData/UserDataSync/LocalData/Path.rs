//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Path: the local-version record path

/// The local-version record path.
pub fn Fn() -> std::path::PathBuf {
	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("sync")
		.join("local.json")
}
