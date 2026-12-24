//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Arguments::Id_Of::Fn: Id_Of
//!

use serde_json::Value;

/// Extracts an identifier from a string or `{ id | name }` object.
pub fn Fn(Value:&Value) -> Option<String> {
	match Value {
		Value::String(ID) if !ID.is_empty() => Some(ID.clone()),

		Value::Object(Object) => {
			Object
				.get("id")
				.or_else(|| Object.get("name"))
				.and_then(Value::as_str)
				.filter(|ID| !ID.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}
