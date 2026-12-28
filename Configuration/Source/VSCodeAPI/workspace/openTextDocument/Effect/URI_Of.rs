//! # VSCodeAPI::workspace::openTextDocument::Effect::URI_Of: tile function

/// Extracts the URI argument from JSON call arguments.
pub(super) fn Fn(Args:&Value) -> Option<String> {

	let Text = match Args {
		Value::Array(Items) => Items.first().and_then(Value::as_str),

		Value::Object(Map) => {
			Map.get("uri").or_else(|| Map.get("0")).and_then(Value::as_str)
		},

		_ => None,
	}?;

	(!Text.is_empty()).then(|| Text.to_string())
}

use serde_json::Value;
