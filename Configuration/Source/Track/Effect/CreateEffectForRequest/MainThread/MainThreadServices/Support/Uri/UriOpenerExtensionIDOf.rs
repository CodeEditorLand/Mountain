//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::Support::Uri::UriOpenerExtensionIDOf: opener extension id reader

use serde_json::Value;

/// Reads an extension identifier (`"id"` or `{ "value": "id" }`) as text.
pub(crate) fn Fn(Value_:&Value) -> String {
	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}
