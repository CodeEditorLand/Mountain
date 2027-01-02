//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::ClearRemote: clears every remote resource and collection in the Land store record

/// Clears every remote resource and collection in the Land store record.
pub fn Fn(Method: &str) -> Result<serde_json::Value, String> {
	super::super::State::WithStore::Fn(Method, |Entries| {
		Entries.insert("resources".into(), json!({}));

		Entries.insert("collections".into(), json!({}));

		Ok(serde_json::Value::Null)
	})
}

use serde_json::json;
