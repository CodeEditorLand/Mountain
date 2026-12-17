//! # Mountain::Track::Effect::CreateEffectForRequest::Utilities::Params
//!
//! ## What this is
//!
//! Positional and named scalar extractors for `Parameters: Value` arguments in
//! `CreateEffectForRequest` handlers: `str_at`, `string_at[_or]`, `val_at`,
//! `u64_at[_or]`, `i64_at[_or]`, `bool_at[_true]`, `obj_*`,
//! `str_obj_or_pos` (accepts array or object shapes), `array_unwrap`,
//! `uri_from_params`, `ensure_array` and `strip_file_uri`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: missing or mistyped values fall back to the
//!   documented default.

use serde_json::{Value, json};

/// str at.
pub fn str_at(p:&Value, n:usize) -> &str { M!(p |> Key(n) |> Texted |> Or("")) }

/// string at.
pub fn string_at(p:&Value, n:usize) -> String {
	M!(p |> Key(n) |> Texted |> Or("") |> Genic)
}

/// string at or.
pub fn string_at_or(p:&Value, n:usize, default:&str) -> String {
	M!(p |> Key(n) |> Texted |> Or(default) |> Genic)
}

/// val at.
pub fn val_at(p:&Value, n:usize) -> Value { M!(p |> Key(n) |> Clone |> Null) }

/// u64 at.
pub fn u64_at(p:&Value, n:usize) -> u64 { M!(p |> Key(n) |> Numbered |> Or(0)) }

/// bool at.
pub fn bool_at(p:&Value, n:usize) -> bool {
	M!(p |> Key(n) |> Flagged |> Or(false))
}

/// bool at true.
pub fn bool_at_true(p:&Value, n:usize) -> bool {
	M!(p |> Key(n) |> Flagged |> Or(true))
}

/// i64 at.
pub fn i64_at(p:&Value, n:usize) -> i64 { M!(Int(p, n, 0)) }

/// i64 at or.
pub fn i64_at_or(p:&Value, n:usize, default:i64) -> i64 {
	M!(Int(p, n, default))
}

/// u64 at or.
pub fn u64_at_or(p:&Value, n:usize, default:u64) -> u64 {
	M!(p |> Key(n) |> Numbered |> Or(default))
}

/// obj str.
pub fn obj_str<'a>(p:&'a Value, key:&str) -> &'a str {
	M!(p |> Key(key) |> Texted |> Or(""))
}

/// obj val.
pub fn obj_val(p:&Value, key:&str) -> Value {
	M!(p |> Key(key) |> Clone |> Null)
}

/// obj bool.
pub fn obj_bool(p:&Value, key:&str) -> bool {
	M!(p |> Key(key) |> Flagged |> Or(false))
}

/// obj f64.
pub fn obj_f64(p:&Value, key:&str) -> Option<f64> { M!(Option_Float(p, key)) }

/// str obj or pos.
pub fn str_obj_or_pos<'a>(p:&'a Value, key:&str, n:usize) -> &'a str {
	match p.as_object() {
		Some(obj) => {
			M!(obj |> Key(key) |> Texted |> Or(""))
		},

		None => M!(p |> Key(n) |> Texted |> Or("")),
	}
}

/// Unwrap one level of outer array: `[payload]` → `payload`, else identity.
/// Handles callers that always wrap in an array vs those that send the value
/// directly.
pub fn array_unwrap(p:&Value) -> Value {
	if p.is_array() { M!(p |> Key(0) |> Clone |> Null) } else { p.clone() }
}

/// Extract a URI parameter that may arrive as `[uri]`, `{uri:...}`, or bare.
pub fn uri_from_params(p:&Value) -> Value {
	if p.is_array() {
		M!(p |> Key(0) |> Clone |> Null)
	} else {
		M!(p |> Key("uri") |> Clone |> Or(p.clone()))
	}
}

/// Ensure the value is a JSON array; wraps non-arrays in `[value]`.
pub fn ensure_array(p:&Value) -> Value {
	if p.is_array() { p.clone() } else { json!([p.clone()]) }
}

/// Strip a leading `file://` or `file:///` scheme. Handles the
/// `file://localhost/...` form by removing the host segment.
pub fn strip_file_uri(input:&str) -> &str {
	match input.strip_prefix("file://") {
		Some(rest) => {
			if rest.starts_with('/') {
				return rest;
			}

			match rest.find('/') {
				Some(idx) => {
					return &rest[idx..];
				},

				None => {},
			}
		},

		None => {},
	}

	input
}
