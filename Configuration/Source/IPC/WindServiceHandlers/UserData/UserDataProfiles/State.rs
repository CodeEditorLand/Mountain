//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::State: process-wide profile registry

/// The process-wide profile registry.
pub(super) fn Fn() -> &'static Mutex<Registry::UserDataProfilesRegistryRow> {
	static Profiles: OnceLock<Mutex<Registry::UserDataProfilesRegistryRow>> =
		OnceLock::new();

	Profiles.get_or_init(|| {
		Mutex::new(Registry::UserDataProfilesRegistryRow::New())
	})
}

use std::sync::{Mutex, OnceLock};

use super::Registry;
