//! # VSCodeAPI::workspace::saveAll::Effect::Include_Of: tile function

/// Extracts the include-untitled flag from JSON call arguments.
pub(super) fn Fn(Args:&Value) -> bool {

	match Args {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_bool).unwrap_or(false)
		},

		Value::Object(Object) => {
			Object
				.get("includeUntitled")
				.or_else(|| Object.get("0"))
				.and_then(Value::as_bool)
				.unwrap_or(false)
		},

		_ => false,
	}
}

use serde_json::Value;
