//! # CreateEffectForRequest::MainThread::Utilities::KeyText: handle-ish value reader

/// Reads a handle-ish value (string, number, boolean or an object carrying one
/// of the known key fields) into its string form.
pub fn Fn(Value: &Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.or_else(|| Object.get("sessionResource"))
				.or_else(|| Object.get("resource"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
