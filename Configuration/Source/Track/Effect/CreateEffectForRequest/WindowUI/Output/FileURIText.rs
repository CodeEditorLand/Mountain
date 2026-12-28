//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::Output::FileURIText: URI-shaped value reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<String>`: reads a URI-shaped value (non-empty string
//!   or `{ external/value/path }` object) into its string form.

/// Reads a URI-shaped value into its string form.
pub fn Fn(Value:&Value) -> Option<String> {

	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

use serde_json::Value;
