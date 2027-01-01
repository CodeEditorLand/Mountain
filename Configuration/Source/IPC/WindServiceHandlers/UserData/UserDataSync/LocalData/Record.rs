//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Record: fn

/// Stores one local resource entry by key and URI.
pub fn Fn(Key:&str, Uri:&str, Content:&str) -> Result<(), String> {
	let Store = super::Open::Fn()?;

	let Key = Key.to_string();

	let Uri = Uri.to_string();

	let Content = Content.to_string();

	Store
		.Modify(|Entries| {
			let mut Resources: serde_json::Map<String, Value> = Entries
				.get("resources")
				.and_then(Value::as_object)
				.cloned()
				.unwrap_or_default();

			let Entry = json!({ "content": Content, "uri": Uri });

			Resources.insert(Key.clone(), Entry.clone());

			Resources.insert(Uri.clone(), Entry);

			Entries.insert(String::from("resources"), Value::Object(Resources));

			((), true)
		})
		.map_err(|Error| format!("local sync record not written: {Error}"))
}

use serde_json::{Value, json};
