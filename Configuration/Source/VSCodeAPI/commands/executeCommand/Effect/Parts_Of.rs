//! # VSCodeAPI::commands::executeCommand::Effect::Parts_Of: tile function

/// Extracts `(command id, args)` from JSON call arguments.
pub(super) fn Fn(Args:&Value) -> (String, Value) {

	match Args {
		Value::Object(Object) => {
			let Args = Object
				.get("args")
				.or_else(|| Object.get("arguments"))
				.cloned()
				.unwrap_or(Value::Null);

			(
				Object
					.get("command")
					.or_else(|| Object.get("commandId"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Args,
			)
		},

		Value::Array(Items) => {
			let Args = Items.get(1).cloned().unwrap_or(Value::Null);

			(
				Items.first().and_then(Value::as_str).unwrap_or("").to_string(),

				Args,
			)
		},

		_ => (String::new(), Value::Null),
	}
}

use serde_json::Value;
