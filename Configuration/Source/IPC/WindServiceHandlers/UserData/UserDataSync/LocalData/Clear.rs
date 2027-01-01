//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Clear: fn

/// Clears the local resource entries.
pub fn Fn() -> Result<(), String> {
	let Store = super::Open::Fn()?;

	Store
		.Modify(|Entries| {
			Entries.insert(String::from("resources"), json!({}));

			((), true)
		})
		.map_err(|Error| format!("local sync record not cleared: {Error}"))
}

use serde_json::json;
