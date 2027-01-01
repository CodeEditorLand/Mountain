//! # CreateEffectForRequest::LanguageFeatures::Support::Params::PreviousResultIDOf: previous-result-id reader
//!
//! ## Contract
//!
//! - `Fn(&Value, usize) -> Option<String>`: reads an optional semantic-token
//!   previous result id as a string from either the positional MainThread array
//!   or a named object.
//!
//! ## Limits
//!
//! - Accepts numeric ids as their decimal string; empty strings are ignored.

/// Reads an optional semantic-token previous result id as a string from either
/// the positional MainThread array or a named object.
pub fn Fn(Parameters: &Value, Index: usize) -> Option<String> {
	fn TextOf(Value: &Value) -> Option<String> {
		match Value {
			Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

			Value::Number(Number) => {
				Number.as_u64().map(|Value_| Value_.to_string())
			},

			Value::Object(Object) => {
				Object
					.get("previousResultId")
					.or_else(|| Object.get("resultId"))
					.or_else(|| Object.get("id"))
					.and_then(TextOf)
			},

			_ => None,
		}
	}

	let Raw = match Parameters {
		Value::Array(_) => {
			Parameters.get(Index).cloned().unwrap_or(Value::Null)
		},

		Value::Object(_) => {
			Parameters
				.get("previousResultId")
				.or_else(|| Parameters.get("previous_result_id"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	TextOf(&Raw)
}

use serde_json::Value;
