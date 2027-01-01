//! # LanguageProviders::Dispatch::ExtensionOf: extension id reader

/// Reads the contributing extension id from named `extensionId` /
/// `extension_id` fields only, so a positional scheme argument is never
/// mistaken for an extension identifier.
pub(super) fn Fn(Params: &Value) -> String {
	match Params {
		Value::Object(Object) => {
			Object
				.get("extensionId")
				.or_else(|| Object.get("extension_id"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
