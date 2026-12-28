//! # VSCodeAPI::window::showInformationMessage::Effect::Parts_Of: tile function

/// Extracts `(message, items)` from JSON call arguments.
pub(super) fn Fn(Args:&Value) -> (String, Value) {

	match Args {
		Value::Array(Items) => {
			let Rest:Vec<Value> = Items.iter().skip(1).cloned().collect();

			(
				Items.first().and_then(Value::as_str).unwrap_or("").to_string(),

				if Rest.is_empty() { Value::Null } else { Value::Array(Rest) },
			)
		},

		Value::Object(Object) => {
			let Items = Object.get("items").cloned().unwrap_or(Value::Null);

			(
				Object
					.get("message")
					.or_else(|| Object.get("0"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Items,
			)
		},

		_ => (String::new(), Value::Null),
	}
}

use serde_json::Value;
