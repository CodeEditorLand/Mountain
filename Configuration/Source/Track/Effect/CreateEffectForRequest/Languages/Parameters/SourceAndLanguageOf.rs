//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Languages::Parameters::SourceAndLanguageOf: source and language-id reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> (String, String)`: reads `(source, languageId)` from the
//!   positional `[source, languageId]` or object `{ source, languageId |
//!   language }` shape.
//!
//! ## Limits
//!
//! - Missing fields yield empty strings.

/// Reads `(source, languageId)` from the positional
/// `[source, languageId]` or object `{ source, languageId | language }` shape.
pub(crate) fn Fn(Parameters:&Value) -> (String, String) {

	match Parameters {
		Value::Array(Items) => {
			(
				Items.first().and_then(Value::as_str).unwrap_or("").to_string(),

				Items.get(1).and_then(Value::as_str).unwrap_or("").to_string(),
			)
		},

		Value::Object(Object) => {
			(
				Object
					.get("source")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				Object
					.get("languageId")
					.or_else(|| Object.get("language"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		_ => (String::new(), String::new()),
	}
}

use serde_json::Value;
