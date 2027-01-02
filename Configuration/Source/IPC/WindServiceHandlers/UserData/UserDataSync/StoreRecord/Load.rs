//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::StoreRecord::Load: reads the store record entries; an empty map when absent or unreadable

/// Reads the store record entries; an empty map when absent or unreadable.
pub fn Fn() -> serde_json::Map<String, Value> {
	let Store = match super::Open::Fn() {
		Ok(Store) => Store,

		Err(_) => {
			return serde_json::Map::new();
		},
	};

	match Store.Load() {
		Ok(Loaded) => Loaded.Record.Entries.into_iter().collect(),

		Err(_) => serde_json::Map::new(),
	}
}

use serde_json::Value;
