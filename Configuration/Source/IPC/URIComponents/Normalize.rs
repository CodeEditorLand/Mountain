//! # LibraryMountain::IPC::URIComponents::Normalize: coerce a raw field into a
//! tagged URI
//!
//! ## Contract
//!
//! - `Fn(Raw:Option<&Value>) -> Value`: turns `Raw` into a tagged URI object:
//!   an object with a `scheme` field is cloned and stamped; a string is parsed
//!   by `FromURL`; an object with a `value` string is parsed by `FromURL`.
//! - `MUST` return a `$mid: 1` object for every input (mechanism: every arm
//!   ends in `StampMidURI::Fn`, `FromURL::Fn` or `FromFilePath::Fn`).
//! - Refuses a missing value, a non-string `value` field and any other shape by
//!   substituting `FromFilePath::Fn("/extensions/unknown")` (mechanism: `match`
//!   fallback arms).
//!
//! ## Limits
//!
//! - A pre-built object is stamped but not repaired: missing URI fields are not
//!   added and extra fields are kept.
//! - The `value` wrapper is unwrapped one level only.

use serde_json::Value;

use crate::IPC::URIComponents::{FromFilePath, FromURL, StampMidURI};

/// Normalises `Raw` into a tagged `URIComponents` object, falling back to
/// `file:///extensions/unknown`.
pub fn Fn(Raw:Option<&Value>) -> Value {

	match Raw {
		Some(Value::Object(Map)) if Map.contains_key("scheme") => {
			StampMidURI::Fn(Value::Object(Map.clone()))
		},

		Some(Value::String(URL)) => FromURL::Fn(URL),

		// {"value": "url_string"} - legacy cache loader format where the URI
		// was mistakenly wrapped in the Identifier shape. Unwrap and parse as
		// URL.
		Some(Value::Object(Map)) if Map.contains_key("value") => {
			match M!(Map |> Key("value")) {
				Some(Value::String(URL)) => FromURL::Fn(URL),

				_ => FromFilePath::Fn("/extensions/unknown"),
			}
		},

		_ => FromFilePath::Fn("/extensions/unknown"),
	}
}
