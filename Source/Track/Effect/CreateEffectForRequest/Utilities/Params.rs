//! Positional and named scalar extractors for `Parameters: Value` arguments
//! in `CreateEffectForRequest` domain handlers. `Parameters` is a single
//! `serde_json::Value` that may be a JSON array (positional) or object
//! (named). The `str_obj_or_pos` helper handles the 7 sites that accept both
//! shapes.

use serde_json::{Value, json};

use Factory::T;

use crate::Template::M;

/// str at.
pub fn str_at(p:&Value, n:usize) -> &str {
	T!(Texted(p, n, ""))
}

/// string at.
pub fn string_at(p:&Value, n:usize) -> String { T!(Owned(p, n, "")) }

/// string at or.
pub fn string_at_or(p:&Value, n:usize, default:&str) -> String {
	T!(Owned(p, n, default))
}

/// val at.
pub fn val_at(p:&Value, n:usize) -> Value {
	T!(Valued(p, n))
}

/// u64 at.
pub fn u64_at(p:&Value, n:usize) -> u64 {
	T!(Numbered(p, n, 0))
}

/// bool at.
pub fn bool_at(p:&Value, n:usize) -> bool {
	T!(p |> Key(n) |> Flagged |> Or(false))
}

/// bool at true.
pub fn bool_at_true(p:&Value, n:usize) -> bool {
	T!(p |> Key(n) |> Flagged |> Or(true))
}

/// i64 at.
pub fn i64_at(p:&Value, n:usize) -> i64 {
	M!(Int(p, n, 0))
}

/// i64 at or.
pub fn i64_at_or(p:&Value, n:usize, default:i64) -> i64 {
	M!(Int(p, n, default))
}

/// u64 at or.
pub fn u64_at_or(p:&Value, n:usize, default:u64) -> u64 {
	T!(Numbered(p, n, default))
}

/// obj str.
pub fn obj_str<'a>(p:&'a Value, key:&str) -> &'a str {
	T!(Texted(p, key, ""))
}

/// obj val.
pub fn obj_val(p:&Value, key:&str) -> Value {
	T!(Valued(p, key))
}

/// obj bool.
pub fn obj_bool(p:&Value, key:&str) -> bool {
	T!(p |> Key(key) |> Flagged |> Or(false))
}

/// obj f64.
pub fn obj_f64(p:&Value, key:&str) -> Option<f64> {
	M!(Option_Float(p, key))
}

/// str obj or pos.
pub fn str_obj_or_pos<'a>(p:&'a Value, key:&str, n:usize) -> &'a str {
	match p.as_object() {
		Some(obj) => T!(Texted(obj, key, "")),

		None => T!(Texted(p, n, "")),
	}
}

/// Unwrap one level of outer array: `[payload]` → `payload`, else identity.
/// Handles callers that always wrap in an array vs those that send the value
/// directly.
pub fn array_unwrap(p:&Value) -> Value {
	if p.is_array() { p.get(0).cloned().unwrap_or_default() } else { p.clone() }
}

/// Extract a URI parameter that may arrive as `[uri]`, `{uri:…}`, or bare.
pub fn uri_from_params(p:&Value) -> Value {
	if p.is_array() {
		p.get(0).cloned().unwrap_or_default()
	} else {
		p.get("uri").cloned().unwrap_or(p.clone())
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
