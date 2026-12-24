//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SCM::BuildURLFromComponents: URI component URL builder

/// Rebuilds a full URL string from a VS Code URI payload JSON object
/// (`{ scheme, authority, path, query, fragment }`). Returns `None` when the
/// scheme field is absent or empty.
pub(in super::super) fn Fn(
	Components:&serde_json::Map<String, Value>,
) -> Option<String> {
	let Scheme = Components.get("scheme").and_then(Value::as_str)?;

	if Scheme.is_empty() {
		return None;
	}

	let Authority =
		Components.get("authority").and_then(Value::as_str).unwrap_or("");

	let Path = Components.get("path").and_then(Value::as_str).unwrap_or("");

	let Query = Components.get("query").and_then(Value::as_str).unwrap_or("");

	let Fragment =
		Components.get("fragment").and_then(Value::as_str).unwrap_or("");

	let mut URL = format!("{}://{}{}", Scheme, Authority, Path);

	if !Query.is_empty() {
		URL.push('?');

		URL.push_str(Query);
	}

	if !Fragment.is_empty() {
		URL.push('#');

		URL.push_str(Fragment);
	}

	Some(URL)
}

use serde_json::Value;
