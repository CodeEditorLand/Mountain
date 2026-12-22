//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Utilities::Params: extractors
//!
//! ## Contract
//!
//! - `StrAt(&Value, usize) -> &str`, `StringAt(&Value, usize) -> String` and
//!   `StringAtOr(&Value, usize, &str) -> String`: positional string extractors
//!   with `""` or the supplied default fallback.
//! - `ValAt(&Value, usize) -> Value`: positional clone with `Null` fallback.
//! - `U64At`, `U64AtOr`, `I64At`, `I64AtOr`: positional integer extractors with
//!   `0` or the supplied default fallback.
//! - `BoolAt` / `BoolAtTrue`: positional boolean extractors with `false` /
//!   `true` fallback.
//! - `ObjStr`, `ObjVal`, `ObjBool`, `ObjF64`: object-field extractors with
//!   `""`, `Null`, `false` or `None` fallback.
//! - `StrObjOrPos(&Value, &str, usize) -> &str`: reads an object key when the
//!   input is an object, otherwise the positional index.
//! - `ArrayUnwrap`, `URIFromParams`, `EnsureArray`: shape adapters for
//!   array-or-bare parameters.
//! - `StripFileURI(&str) -> PathBuf`: converts a `file://` URI (or bare path)
//!   to a native path through `Url::to_file_path`, so percent escapes and the
//!   Windows `/C:/...` drive form become a filesystem path.
//! - Refuses to fail on a missing or mistyped value: every extractor returns
//!   its documented default (mechanism: `Option`/`Or`).
//!
//! ## Limits
//!
//! - Does not distinguish a missing value from an empty string, zero, `false`
//!   or `None`.
//! - Does not coerce between shapes except where `StrObjOrPos`, `ArrayUnwrap`,
//!   `URIFromParams` and `EnsureArray` say so.
//!
//! Cohesive mechanism: the extractors form one parameter vocabulary read by
//! `CreateEffectForRequest` handlers.

use serde_json::{Value, json};

/// Returns the string at positional index `n`, or `""` when missing or not a
/// string.
pub fn StrAt(p:&Value, n:usize) -> &str { M!(p |> Key(n) |> Texted |> Or("")) }

/// Returns an owned string at positional index `n`, or `""` when missing or
/// not a string.
pub fn StringAt(p:&Value, n:usize) -> String {

	M!(p |> Key(n) |> Texted |> Or("") |> Genic)
}

/// Returns the string at positional index `n`, or `default` when missing or
/// not a string.
pub fn StringAtOr(p:&Value, n:usize, default:&str) -> String {

	M!(p |> Key(n) |> Texted |> Or(default) |> Genic)
}

/// Returns a clone of the value at positional index `n`, or `Null` when
/// missing.
pub fn ValAt(p:&Value, n:usize) -> Value { M!(p |> Key(n) |> Clone |> Null) }

/// Returns the unsigned integer at positional index `n`, or `0` when missing
/// or not a number.
pub fn U64At(p:&Value, n:usize) -> u64 { M!(p |> Key(n) |> Numbered |> Or(0)) }

/// Returns the boolean at positional index `n`, or `false` when missing or
/// not a boolean.
pub fn BoolAt(p:&Value, n:usize) -> bool {

	M!(p |> Key(n) |> Flagged |> Or(false))
}

/// Returns the boolean at positional index `n`, or `true` when missing or not
/// a boolean.
pub fn BoolAtTrue(p:&Value, n:usize) -> bool {

	M!(p |> Key(n) |> Flagged |> Or(true))
}

/// Returns the signed integer at positional index `n`, or `0` when missing or
/// not a number.
pub fn I64At(p:&Value, n:usize) -> i64 { M!(Int(p, n, 0)) }

/// Returns the signed integer at positional index `n`, or `default` when
/// missing or not a number.
pub fn I64AtOr(p:&Value, n:usize, default:i64) -> i64 { M!(Int(p, n, default)) }

/// Returns the unsigned integer at positional index `n`, or `default` when
/// missing or not a number.
pub fn U64AtOr(p:&Value, n:usize, default:u64) -> u64 {

	M!(p |> Key(n) |> Numbered |> Or(default))
}

/// Returns the string field `key`, or `""` when missing or not a string.
pub fn ObjStr<'a>(p:&'a Value, key:&str) -> &'a str {

	M!(p |> Key(key) |> Texted |> Or(""))
}

/// Returns a clone of the field `key`, or `Null` when missing.
pub fn ObjVal(p:&Value, key:&str) -> Value {

	M!(p |> Key(key) |> Clone |> Null)
}

/// Returns the boolean field `key`, or `false` when missing or not a boolean.
pub fn ObjBool(p:&Value, key:&str) -> bool {

	M!(p |> Key(key) |> Flagged |> Or(false))
}

/// Returns the floating-point field `key` when present and numeric, otherwise
/// `None`.
pub fn ObjF64(p:&Value, key:&str) -> Option<f64> { M!(Option_Float(p, key)) }

/// Returns the string at object field `key` when the input is an object,
/// otherwise at positional index `n`; `""` when missing.
pub fn StrObjOrPos<'a>(p:&'a Value, key:&str, n:usize) -> &'a str {

	match p.as_object() {
		Some(obj) => {
			M!(obj |> Key(key) |> Texted |> Or(""))
		},

		None => M!(p |> Key(n) |> Texted |> Or("")),
	}
}

/// Unwraps one level of outer array (`[payload]` becomes `payload`); returns
/// the input unchanged otherwise.
///
/// Handles callers that always wrap in an array versus those that send the
/// value directly.
pub fn ArrayUnwrap(p:&Value) -> Value {

	if p.is_array() { M!(p |> Key(0) |> Clone |> Null) } else { p.clone() }
}

/// Extracts a URI parameter that may arrive as `[uri]`, `{uri: ...}`, or
/// bare; returns the input when no `uri` key is present.
pub fn URIFromParams(p:&Value) -> Value {

	if p.is_array() {
		M!(p |> Key(0) |> Clone |> Null)
	} else {
		M!(p |> Key("uri") |> Clone |> Or(p.clone()))
	}
}

/// Returns the value unchanged when it is a JSON array; wraps any other value
/// in a one-element array.
pub fn EnsureArray(p:&Value) -> Value {

	if p.is_array() { p.clone() } else { json!([p.clone()]) }
}

/// Converts a `file://` URI (or bare path) to a native filesystem path.
///
/// A literal `file://` strip left `/C:/...` on Windows, which no file API
/// accepts; `Url::to_file_path` decodes the drive form and percent escapes.
pub fn StripFileURI(input:&str) -> std::path::PathBuf {

	crate::IPC::URIComponents::FromFilePath::ToPath(input)
}
