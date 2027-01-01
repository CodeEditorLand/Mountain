//! # WindowDialogs::Dialog::ShowOpenDialog::Text_Of: non-empty string field reader

/// Reads a non-empty string field from `<Options>` (unwrapping `{ "value": ...
/// }`).
pub(crate) fn Fn(Options: &Value, Key: &str) -> Option<String> {
	Options
		.get(Key)
		.and_then(|Each| Each.get("value").or(Some(Each)))
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string)
}

use serde_json::Value;
