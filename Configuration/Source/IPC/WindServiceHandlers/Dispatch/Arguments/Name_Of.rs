//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Arguments::Name_Of::Fn: Name_Of
//!

/// Extracts a display name from a string or `{ name }` object.
pub fn Fn(Value:&Value) -> Option<String> {
	match Value {
		Value::String(Name) if !Name.is_empty() => Some(Name.clone()),

		Value::Object(Object) => {
			Object
				.get("name")
				.and_then(Value::as_str)
				.filter(|Name| !Name.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

use serde_json::Value;
