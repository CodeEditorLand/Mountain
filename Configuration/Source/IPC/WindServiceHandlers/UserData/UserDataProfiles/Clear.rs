//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataProfiles::Clear: reset the profile registry

/// Drops every non-default profile and workspace association (tests).
pub fn Fn() {

	if let Ok(mut Registry) = State::Fn().lock() {
		*Registry = Registry::UserDataProfilesRegistryRow::New();
	}
}

use super::{Registry, State};
