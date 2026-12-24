//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Profiles_Root: profile data directory
//!

/// Location directory for profile data (informational; not created).
pub(super) fn Fn() -> std::path::PathBuf {
	dirs::data_dir()
		.map(|Data| Data.join("Land").join("profiles"))
		.unwrap_or_else(|| std::path::PathBuf::from("profiles"))
}
