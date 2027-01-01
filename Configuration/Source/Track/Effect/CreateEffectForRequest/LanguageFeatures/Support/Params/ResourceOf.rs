//! # CreateEffectForRequest::LanguageFeatures::Support::Params::ResourceOf: resource argument reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: reads the resource argument of a `provide*` call
//!   from either the positional MainThread array (`[handle, resource, ...]`) or
//!   a named object.
//!
//! ## Limits
//!
//! - Returns `null` when no resource/uri field is present.

/// Reads the resource argument of a `provide*` call from either the positional
/// MainThread array (`[handle, resource, ...]`) or a named object.
pub fn Fn(Parameters: &Value) -> Value {
	match Parameters {
		Value::Array(_) => Parameters.get(1).cloned().unwrap_or(Value::Null),

		Value::Object(_) => {
			Parameters
				.get("resource")
				.or_else(|| Parameters.get("uri"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}
}

use serde_json::Value;
