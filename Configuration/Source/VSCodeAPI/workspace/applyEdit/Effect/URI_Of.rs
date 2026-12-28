//! # VSCodeAPI::workspace::applyEdit::Effect::URI_Of: tile function

/// Extracts a URI string from a string or nested URI object.
pub(super) fn Fn(Value_:Option<&Value>) -> Option<String> {

	match Value_? {
		Value::String(Text) => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("external"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.map(str::to_string)
		},

		_ => None,
	}
}

use serde_json::Value;
