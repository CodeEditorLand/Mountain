//! # LanguageProviders::Dispatch::SchemeOf: scheme reader

/// Reads the second positional string or named `scheme` field.
pub(super) fn Fn(Params: &Value) -> String {
	match Params {
		Value::Array(Items) => {
			Items.get(1).and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Object) => {
			Object
				.get("scheme")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
