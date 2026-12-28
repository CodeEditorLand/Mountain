//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::StringValue: string or `{ value }` reader
//!
//! ## Contract
//!
//! - `Fn(Option<&Value>) -> Option<String>`: reads a string or `{ value }`
//!   quoting DTO into a non-empty string.
//!
//! ## Limits
//!
//! - Returns `None` for missing, empty or non-string values.

/// Reads a string or `{ value }` quoting DTO into a non-empty string.
pub(super) fn Fn(Value:Option<&Value>) -> Option<String> {

	match Value {
		Some(Value::String(Text)) if !Text.trim().is_empty() => {
			Some(Text.clone())
		},

		Some(Value::Object(Map)) => {
			Map.get("value")
				.and_then(Value::as_str)
				.filter(|Text| !Text.trim().is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

use serde_json::Value;
