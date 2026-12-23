//! # LibraryMountain::VSCode::base::common::uri::URI::revive: coerce a raw field
//! into a tagged URI payload
//!
//! ## Contract
//!
//! - `Fn(Raw:Option<&Value>) -> Value`: turns `Raw` into a tagged URI payload:
//!   an object with a `scheme` field is cloned and stamped; a string is parsed
//!   by `parse`; an object with a `value` string is parsed by `parse`.
//! - `MUST` return a `$mid: 1` object for every input (mechanism: every arm
//!   ends in `toJSON::Fn`, `parse::Fn` or `file::Fn`).
//! - Refuses a missing value, a non-string `value` field and any other shape by
//!   substituting `file::Fn("/extensions/unknown")` (mechanism: `match`
//!   fallback arms).
//! - `SURFACE`: `VSCode/base/common/uri/URI/revive`.
//!
//! ## Limits
//!
//! - A pre-built object is stamped but not repaired: missing URI fields are not
//!   added and extra fields are kept.
//! - The `value` wrapper is unwrapped one level only.

use serde_json::Value;

use crate::VSCode::base::common::uri::URI::{file, parse, toJSON};

/// Surface id of this module in the `VSCode/<module-path>/<Symbol>/<member>`
/// grammar.
pub const SURFACE:&str = "VSCode/base/common/uri/URI/revive";

/// Normalises `Raw` into a tagged URI payload, falling back to
/// `file:///extensions/unknown`.
pub fn Fn(Raw:Option<&Value>) -> Value {
	match Raw {
		Some(Value::Object(Map)) if Map.contains_key("scheme") => {
			toJSON::Fn(Value::Object(Map.clone()))
		},

		Some(Value::String(URL)) => parse::Fn(URL),

		// {"value": "url_string"} - legacy cache loader format where the URI
		// was mistakenly wrapped in the Identifier shape. Unwrap and parse as
		// URL.
		Some(Value::Object(Map)) if Map.contains_key("value") => {
			match M!(Map |> Key("value")) {
				Some(Value::String(URL)) => parse::Fn(URL),

				_ => file::Fn("/extensions/unknown"),
			}
		},

		_ => file::Fn("/extensions/unknown"),
	}
}
