//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::State: process-wide profile registry
//!

/// The process-wide profile registry.
pub(super) fn Fn() -> &'static Mutex<Registry::Struct> {
	static Profiles:OnceLock<Mutex<Registry::Struct>> = OnceLock::new();

	Profiles.get_or_init(|| Mutex::new(Registry::Struct::New()))
}

use std::sync::{Mutex, OnceLock};

use super::Registry;
