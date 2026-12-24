//! # LibraryMountain::IPC::WindServiceHandlers::Shared::URLHandler::Create_URI::Fn: Create_URI
//!

use serde_json::{Value, json};

use crate::dev_log;

/// Builds a URI string from a URI string or `{ scheme, authority, path,
/// query, fragment }` options.
pub fn Fn(Options:&Value) -> Option<String> {
	match Options {
		Value::String(URI) if !URI.is_empty() => Some(URI.clone()),

		Value::Object(Object) => {
			let Scheme = Object.get("scheme").and_then(Value::as_str)?;

			if Scheme.is_empty() {
				return None;
			}

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			let mut URI = format!(
				"{}://{}{}",
				Scheme,
				Object.get("authority").and_then(Value::as_str).unwrap_or(""),
				Path
			);

			if !Query.is_empty() {
				URI.push('?');

				URI.push_str(Query);
			}

			if !Fragment.is_empty() {
				URI.push('#');

				URI.push_str(Fragment);
			}

			Some(URI)
		},

		_ => None,
	}
}
