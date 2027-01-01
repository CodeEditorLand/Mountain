//! # CreateEffectForRequest::MainThread::URIText: URI-shaped value reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: reads a URI-shaped value (bare string or
//!   `URIComponents` object) into its string form; unknown shapes yield an
//!   empty string.
//!
//! ## Limits
//!
//! - Reads only `external`, `value` and `path` from an object; no URI parsing.

/// Reads a URI-shaped value (bare string or `URIComponents` object) into its
/// string form.
pub fn Fn(Value: &Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
