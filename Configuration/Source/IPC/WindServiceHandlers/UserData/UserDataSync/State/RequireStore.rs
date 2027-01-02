//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::RequireStore: the store to use for a channel method, or `Err` naming the method

/// The store to use for a channel method, or `Err` naming the method.
pub fn Fn(Method: &str) -> Result<StoreConfiguration, String> {
	match super::UsableStore::Fn() {
		Some(Store) => Ok(Store),

		None => {
			Err(format!(
				"Settings Sync store is not configured in Land: {Method} requires configurationSync.store naming the Land store (fiddee://sync-store); nothing was changed"
			))
		},
	}
}

use super::StoreConfiguration;
