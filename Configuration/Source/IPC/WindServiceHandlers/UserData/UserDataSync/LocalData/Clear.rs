//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Clear: clears the local resource entries

/// Clears the local resource entries.
pub fn Fn() -> Result<(), String> {
	let Store = super::Open::Fn()?;

	Store
		.Modify(|Entries| {
			let mut Parsed: serde_json::Map<String, Value> =
				std::mem::take(&mut *Entries).into_iter().collect();

			Parsed.insert(String::from("resources"), json!({}));

			*Entries = Parsed.into_iter().collect();

			((), true)
		})
		.map_err(|Error| format!("local sync record not cleared: {Error}"))?;

	Ok(())
}

use serde_json::{Value, json};
