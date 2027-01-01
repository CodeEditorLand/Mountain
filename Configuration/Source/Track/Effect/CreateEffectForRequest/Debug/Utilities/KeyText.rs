//! # CreateEffectForRequest::Debug::Utilities::KeyText: handle-ish value reader

/// Reads a handle-ish value (string, number or object) into its string form.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Runtime::Debug) fn Fn(
	Value: &Value,
) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
