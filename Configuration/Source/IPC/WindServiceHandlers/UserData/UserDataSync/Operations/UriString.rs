//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations::UriString: one resource URI string from a URI-shaped argument

/// One resource URI string from a URI-shaped argument.
pub fn Fn(Value: &serde_json::Value) -> Option<String> {
	let Scheme = Value.get("scheme").and_then(serde_json::Value::as_str)?;

	let Path =
		Value.get("path").and_then(serde_json::Value::as_str).unwrap_or("");

	Some(format!("{Scheme}://{Path}"))
}
