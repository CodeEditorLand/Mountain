//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::Output::FieldOrAt: named-or-positional string reader
//!
//! ## Contract
//!
//! - `Fn(&Value, &str, usize) -> String`: reads a string field from either a
//!   named object or the positional index; returns `""` when absent.

/// Reads a string field from either a named object or the positional index.
pub fn Fn(Parameters: &Value, Name: &str, Index: usize) -> String {
	match Parameters {
		Value::Array(_) => {
			Parameters
				.get(Index)
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		Value::Object(Object) => {
			Object.get(Name).and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
