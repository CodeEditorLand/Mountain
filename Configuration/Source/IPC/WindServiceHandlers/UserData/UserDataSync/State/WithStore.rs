//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State::WithStore: fn

/// Runs one store protocol transaction on the Land store record.
pub fn Fn<T, F:FnOnce(&mut serde_json::Map<String, Value>) -> Result<T, String>>(
	Method:&str,

	Apply:F,
) -> Result<T, String> {
	let _Store = super::RequireStore::Fn(Method)?;

	let Opened = super::super::StoreRecord::Open::Fn()?;

	let mut Loaded = Opened
		.Load()
		.map_err(|Error| format!("sync store unreadable: {Error}"))?;

	let mut Entries: serde_json::Map<String, Value> =
		std::mem::take(&mut Loaded.Record.Entries).into_iter().collect();

	if !Entries.contains_key("version") {
		Entries.insert("version".into(), json!(1));
	}

	if !Entries.contains_key("session") {
		Entries.insert(
			"session".into(),
			json!(super::super::StoreRoot::Fn::NewSession()),
		);
	}

	if !Entries.contains_key("resources") {
		Entries.insert("resources".into(), json!({}));
	}

	if !Entries.contains_key("collections") {
		Entries.insert("collections".into(), json!({}));
	}

	let Result = Apply(&mut Entries);

	Loaded.Record.Entries = Entries.into_iter().collect();

	Opened
		.Save(&Loaded.Record.Entries)
		.map_err(|Error| format!("sync store not written: {Error}"))?;

	Result
}

use serde_json::{Value, json};
