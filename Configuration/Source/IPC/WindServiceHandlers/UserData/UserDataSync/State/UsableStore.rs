//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::UsableStore: the usable store: the active store when it names the Land store

/// The usable store: the active store when it names the Land store.
pub fn Fn() -> Option<StoreConfiguration> {
	let Store = super::ActiveStore::Fn()?;

	if super::super::StoreRoot::IsLandStore::Fn(&Store.Url) {
		Some(Store)
	} else {
		None
	}
}

use super::StoreConfiguration;
