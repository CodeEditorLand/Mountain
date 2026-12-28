//! # LibraryMountain::VSCode::base::common::uri::URI::revive: coerce a raw field
//! into a tagged URI payload
//!
//! ## Contract
//!
//! - `Fn(Raw:Option<&Value>) -> Value`: turns `Raw` into a tagged URI payload:
//!   an object carrying `scheme` (or the `$mid` marker) is cloned, stamped and
//!   has its missing/falsy components defaulted to `""` exactly like VS Code's
//!   `new Uri(components)` (`schemeOrData.scheme || _empty`, ...); a string is
//!   parsed by `parse`; an object with a `value` string is parsed by `parse`.
//!   Extra fields (`$mid`, `external`, `fsPath`, `_sep`) are kept so the
//!   renderer's cached state survives revival (`uri.ts:408-419`).
//! - `MUST` return a `$mid: 1` object for every input (mechanism: every arm
//!   ends in `toJSON::Fn`, `parse::Fn` or `file::Fn`).
//! - Refuses a missing value, a non-string `value` field and any other shape by
//!   substituting `file::Fn("/extensions/unknown")` (mechanism: `match`
//!   fallback arms; Land's compatibility fallback for absent extension
//!   locations).
//! - `Surface::Const`: `VSCode/base/common/uri/URI/revive`.
//!
//! ## Limits
//!
//! - A pre-built object is stamped and defaulted but not validated: an illegal
//!   scheme is kept rather than thrown on (VS Code's `URI.revive` also skips
//!   `_validateUri`).
//! - The `value` wrapper is unwrapped one level only.
//! - Unlike VS Code's `URI.revive(undefined|null)` (which returns the falsy
//!   input), Land always returns a payload and falls back to
//!   `file:///extensions/unknown`.

/// Normalises `Raw` into a tagged URI payload, falling back to
/// `file:///extensions/unknown`.
pub fn Fn(Raw:Option<&Value>) -> Value {

	match Raw {
		Some(Value::Object(Map))

			if Map.contains_key("scheme") || Map.contains_key("$mid") =>
		{
			let mut Normalized = Map.clone();

			for Field in ["scheme", "authority", "path", "query", "fragment"] {
				Default(Field, &mut Normalized);
			}

			toJSON::Fn(Value::Object(Normalized))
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

/// Applies `components[Field] || ''`: missing, `null`, `false` and numeric
/// zero become the empty string; every other value is kept.
fn Default(Field:&str, Map:&mut serde_json::Map<String, Value>) {

	let Replace = match Map.get(Field) {
		None | Some(Value::Null) => true,

		Some(Value::Bool(Flag)) => !*Flag,

		Some(Value::Number(Number)) => Number.as_f64() == Some(0.0),

		_ => false,
	};

	if Replace {
		Map.insert(Field.to_string(), Value::String(String::new()));
	}
}

/// Surface id constant.
#[path = "revive/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "revive/Test.rs"]
mod Test;

use serde_json::Value;

use crate::VSCode::base::common::uri::URI::{file, parse, toJSON};
