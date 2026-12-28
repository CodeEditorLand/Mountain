//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Documents::URI::URIString: URI-shaped value to string
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: converts a URI-shaped JSON value (a string, `{
//!   external }`, `{ value }` or a serialized URIComponents object) into a URI
//!   string.
//!
//! ## Limits
//!
//! - Returns an empty string for any other shape or an object without a path.

/// Converts a URI-shaped JSON value (a string, `{ external }`, `{ value }` or
/// a serialized URIComponents object) into a URI string.
pub(in super::super) fn Fn(Value_:&Value) -> String {

	match Value_ {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				return Text.to_string();
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				return Text.to_string();
			}

			let Scheme = Object
				.get("scheme")
				.or_else(|| Object.get("_scheme"))
				.and_then(Value::as_str)
				.unwrap_or("file");

			let Authority = Object
				.get("authority")
				.or_else(|| Object.get("_authority"))
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path = Object
				.get("path")
				.or_else(|| Object.get("_path"))
				.and_then(Value::as_str)
				.unwrap_or("");

			if Path.is_empty() {
				String::new()
			} else {
				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => String::new(),
	}
}

use serde_json::Value;
