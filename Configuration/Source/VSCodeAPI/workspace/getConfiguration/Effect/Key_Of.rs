//! # VSCodeAPI::workspace::getConfiguration::Effect::Key_Of: tile function

/// Extracts the key argument from JSON call arguments.
pub(super) fn Fn(Args:&Value) -> Option<&Value> {

	match Args {
		Value::Array(Items) => Items.first(),

		Value::Object(Map) => Map.get("key").or_else(|| Map.get("0")),

		_ => None,
	}
}

use serde_json::Value;
