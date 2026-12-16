//! Positional and named scalar extractors for `Parameters: Value` arguments
//! in `CreateEffectForRequest` domain handlers. `Parameters` is a single
//! `serde_json::Value` that may be a JSON array (positional) or object
//! (named). The `str_obj_or_pos` helper handles the 7 sites that accept both
//! shapes.

use serde_json::{Value, json};

/// str at.
pub fn str_at(p:&Value, n:usize) -> &str {
	(p).get(n).and_then(::serde_json::Value::as_str).unwrap_or("")
}

/// string at.
pub fn string_at(p:&Value, n:usize) -> String {
	(p).get(n).and_then(::serde_json::Value::as_str).unwrap_or("").to_string()
}

/// string at or.
pub fn string_at_or(p:&Value, n:usize, default:&str) -> String {
	(p).get(n)
		.and_then(::serde_json::Value::as_str)
		.unwrap_or(default)
		.to_string()
}

/// val at.
pub fn val_at(p:&Value, n:usize) -> Value {
	(p).get(n).cloned().unwrap_or(::serde_json::Value::Null)
}

/// u64 at.
pub fn u64_at(p:&Value, n:usize) -> u64 {
	(p).get(n).and_then(::serde_json::Value::as_u64).unwrap_or(0)
}

/// bool at.
pub fn bool_at(p:&Value, n:usize) -> bool {
	(p).get(n).and_then(::serde_json::Value::as_bool).unwrap_or(false)
}

/// bool at true.
pub fn bool_at_true(p:&Value, n:usize) -> bool {
	(p).get(n).and_then(::serde_json::Value::as_bool).unwrap_or(true)
}

/// i64 at.
pub fn i64_at(p:&Value, n:usize) -> i64 {
	(p).get(n).and_then(::serde_json::Value::as_i64).unwrap_or(0)
}

/// i64 at or.
pub fn i64_at_or(p:&Value, n:usize, default:i64) -> i64 {
	(p).get(n).and_then(::serde_json::Value::as_i64).unwrap_or(default)
}

/// u64 at or.
pub fn u64_at_or(p:&Value, n:usize, default:u64) -> u64 {
	(p).get(n).and_then(::serde_json::Value::as_u64).unwrap_or(default)
}

/// obj str.
pub fn obj_str<'a>(p:&'a Value, key:&str) -> &'a str {
	(p).get(key).and_then(::serde_json::Value::as_str).unwrap_or("")
}

/// obj val.
pub fn obj_val(p:&Value, key:&str) -> Value {
	(p).get(key).cloned().unwrap_or(::serde_json::Value::Null)
}

/// obj bool.
pub fn obj_bool(p:&Value, key:&str) -> bool {
	(p).get(key).and_then(::serde_json::Value::as_bool).unwrap_or(false)
}

/// obj f64.
pub fn obj_f64(p:&Value, key:&str) -> Option<f64> {
	(p).get(key).and_then(::serde_json::Value::as_f64)
}

/// str obj or pos.
pub fn str_obj_or_pos<'a>(p:&'a Value, key:&str, n:usize) -> &'a str {
	match p.as_object() {
		Some(obj) => {
			(obj).get(key).and_then(::serde_json::Value::as_str).unwrap_or("")
		},

		None => (p).get(n).and_then(::serde_json::Value::as_str).unwrap_or(""),
	}
}

/// Unwrap one level of outer array: `[payload]` → `payload`, else identity.
/// Handles callers that always wrap in an array vs those that send the value
/// directly.
pub fn array_unwrap(p:&Value) -> Value {
	if p.is_array() { p.get(0).cloned().unwrap_or_default() } else { p.clone() }
}

/// Extract a URI parameter that may arrive as `[uri]`, `{uri:...}`, or bare.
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
