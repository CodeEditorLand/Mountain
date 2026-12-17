//! # Mountain::Track::Effect::CreateEffectForRequest::Utilities::Params
//!
//! ## What this is
//!
//! Positional and named scalar extractors for `Parameters: Value` arguments in
//! `CreateEffectForRequest` handlers: `StrAt`, `StringAt[_or]`, `ValAt`,
//! `U64At[_or]`, `I64At[_or]`, `BoolAt[_true]`, `obj_*`,
//! `StrObjOrPos` (accepts array or object shapes), `ArrayUnwrap`,
//! `URIFromParams`, `EnsureArray` and `StripFileURI`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: missing or mistyped values fall back to the
//!   documented default.

use serde_json::{Value, json};

/// str at.
pub fn StrAt(p:&Value, n:usize) -> &str { M!(p |> Key(n) |> Texted |> Or("")) }

/// string at.
pub fn StringAt(p:&Value, n:usize) -> String {
	M!(p |> Key(n) |> Texted |> Or("") |> Genic)
}

/// string at or.
pub fn StringAtOr(p:&Value, n:usize, default:&str) -> String {
	M!(p |> Key(n) |> Texted |> Or(default) |> Genic)
}

/// val at.
pub fn ValAt(p:&Value, n:usize) -> Value { M!(p |> Key(n) |> Clone |> Null) }

/// u64 at.
pub fn U64At(p:&Value, n:usize) -> u64 { M!(p |> Key(n) |> Numbered |> Or(0)) }

/// bool at.
pub fn BoolAt(p:&Value, n:usize) -> bool {
	M!(p |> Key(n) |> Flagged |> Or(false))
}

/// bool at true.
pub fn BoolAtTrue(p:&Value, n:usize) -> bool {
	M!(p |> Key(n) |> Flagged |> Or(true))
}

/// i64 at.
pub fn I64At(p:&Value, n:usize) -> i64 { M!(Int(p, n, 0)) }

/// i64 at or.
pub fn I64AtOr(p:&Value, n:usize, default:i64) -> i64 {
	M!(Int(p, n, default))
}

/// u64 at or.
pub fn U64AtOr(p:&Value, n:usize, default:u64) -> u64 {
	M!(p |> Key(n) |> Numbered |> Or(default))
}

/// obj str.
pub fn ObjStr<'a>(p:&'a Value, key:&str) -> &'a str {
	M!(p |> Key(key) |> Texted |> Or(""))
}

/// obj val.
pub fn ObjVal(p:&Value, key:&str) -> Value {
	M!(p |> Key(key) |> Clone |> Null)
}

/// obj bool.
pub fn ObjBool(p:&Value, key:&str) -> bool {
	M!(p |> Key(key) |> Flagged |> Or(false))
}

/// obj f64.
pub fn ObjF64(p:&Value, key:&str) -> Option<f64> { M!(Option_Float(p, key)) }

/// str obj or pos.
pub fn StrObjOrPos<'a>(p:&'a Value, key:&str, n:usize) -> &'a str {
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
pub fn ArrayUnwrap(p:&Value) -> Value {
	if p.is_array() { M!(p |> Key(0) |> Clone |> Null) } else { p.clone() }
}

/// Extract a URI parameter that may arrive as `[uri]`, `{uri:...}`, or bare.
pub fn URIFromParams(p:&Value) -> Value {
	if p.is_array() {
		M!(p |> Key(0) |> Clone |> Null)
	} else {
		M!(p |> Key("uri") |> Clone |> Or(p.clone()))
	}
}

/// Ensure the value is a JSON array; wraps non-arrays in `[value]`.
pub fn EnsureArray(p:&Value) -> Value {
	if p.is_array() { p.clone() } else { json!([p.clone()]) }
}

/// Strip a leading `file://` or `file:///` scheme. Handles the
/// `file://localhost/...` form by removing the host segment.
pub fn StripFileURI(input:&str) -> &str {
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
