//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::LocalData::Content: resolves the stored local content for one resource URI

/// Resolves the stored local content for one resource URI.
pub fn Fn(Uri: &str) -> Option<String> {
	let Resources = super::Load::Fn();

	let Direct = Resources
		.get(Uri)
		.and_then(|Entry| Entry.get("content"))
		.and_then(Value::as_str)
		.map(str::to_string);

	if Direct.is_some() {
		return Direct;
	}

	let Base = Uri.rsplit('/').next().unwrap_or(Uri);

	Resources
		.iter()
		.find(|(_, Entry)| {
			Entry
				.get("uri")
				.and_then(Value::as_str)
				.map(|Each| Each.rsplit('/').next().unwrap_or(Each) == Base)
				.unwrap_or(false)
		})
		.and_then(|(_, Entry)| Entry.get("content"))
		.and_then(Value::as_str)
		.map(str::to_string)
}

use serde_json::Value;
