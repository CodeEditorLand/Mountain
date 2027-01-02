//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Load: reads the local resource entries

/// Reads the local resource entries.
pub fn Fn() -> serde_json::Map<String, Value> {
	let Store = match super::Open::Fn() {
		Ok(Store) => Store,

		Err(_) => {
			return serde_json::Map::new();
		},
	};

	match Store.Load() {
		Ok(Loaded) => {
			Loaded
				.Record
				.Entries
				.get("resources")
				.and_then(Value::as_object)
				.cloned()
				.unwrap_or_default()
		},

		Err(_) => serde_json::Map::new(),
	}
}

use serde_json::Value;
