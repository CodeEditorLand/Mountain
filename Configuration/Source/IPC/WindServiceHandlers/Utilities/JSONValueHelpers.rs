//! # LibraryMountain::IPC::WindServiceHandlers::Utilities::JSONValueHelpers: coercers
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Option<String>`: reads a string, else the `external` field,
//!   else the `path` field.
//! - `ArgStr(&[Value], usize) -> &str`, `ArgString`, `ArgStringOr`: read a
//!   string at the index, defaulting to `""` or the given default.
//! - `ArgVal(&[Value], usize) -> Value`: clones the value at the index, or
//!   `Value::Null`.
//! - `ArgU64`, `ArgU64Or`, `ArgI64`, `ArgF64`, `ArgBool`, `ArgBoolTrue`: read a
//!   typed scalar at the index, defaulting to `0`, the given default, `false`
//!   or `true`.
//! - `ReqStr(&[Value], usize, &str) -> Result<&str, String>` and `ReqString`:
//!   read a required string at the index, or `Err(msg)`.
//! - `MUST` treat a missing or mistyped value as the default; the `Arg*`
//!   helpers never fail.
//! - Refuses a missing or non-string required value with `Err(msg)` (mechanism:
//!   `Option::ok_or_else` via `Require`).
//!
//! ## Limits
//!
//! - Numeric readers accept only the exact JSON number type (`as_u64`,
//!   `as_i64`, `as_f64`); a numeric string is treated as missing.
//! - `ArgBoolTrue` returns `true` for a missing or non-boolean value.

use serde_json::Value;

/// Extracts a string from a JSON string or a `URIComponents` object
/// (`external` or `path`).
pub fn Fn(Value:&Value) -> Option<String> {

	M!(Value
		|> Str
		|> Map(str::to_string)
		|> Or_Else(|| M!(Value
			|> Key("external")
			|> Texted
			|> Map(str::to_string)))
		|> Or_Else(|| M!(Value
			|> Key("path")
			|> Texted
			|> Map(str::to_string))))
}

/// Returns the string at `n`, or `""` when missing or not a string.
pub fn ArgStr(args:&[Value], n:usize) -> &str {

	M!(args |> Key(n) |> Texted |> Or(""))
}

/// Returns an owned copy of the string at `n`, or `""`.
pub fn ArgString(args:&[Value], n:usize) -> String {

	M!(args |> Key(n) |> Texted |> Or("") |> Genic)
}

/// Returns the string at `n`, or `default` when missing or not a string.
pub fn ArgStringOr(args:&[Value], n:usize, default:&str) -> String {

	M!(args |> Key(n) |> Texted |> Or(default) |> Genic)
}

/// Returns a clone of the value at `n`, or `Value::Null`.
pub fn ArgVal(args:&[Value], n:usize) -> Value {

	M!(args |> Key(n) |> Clone |> Null)
}

/// Returns the unsigned integer at `n`, or `0`.
pub fn ArgU64(args:&[Value], n:usize) -> u64 {

	M!(args |> Key(n) |> Numbered |> Or(0))
}

/// Returns the unsigned integer at `n`, or `default`.
pub fn ArgU64Or(args:&[Value], n:usize, default:u64) -> u64 {

	M!(args |> Key(n) |> Numbered |> Or(default))
}

/// Returns the signed integer at `n`, or `0`.
pub fn ArgI64(args:&[Value], n:usize) -> i64 { M!(Int(args, n, 0)) }

/// Returns the float at `n`, or `0.0`.
pub fn ArgF64(args:&[Value], n:usize) -> f64 { M!(Float(args, n, 0.0)) }

/// Returns the boolean at `n`, or `false`.
pub fn ArgBool(args:&[Value], n:usize) -> bool {

	M!(args |> Key(n) |> Flagged |> Or(false))
}

/// Returns the boolean at `n`, or `true` when missing or not a boolean.
pub fn ArgBoolTrue(args:&[Value], n:usize) -> bool {

	M!(args |> Key(n) |> Flagged |> Or(true))
}

/// Returns the string at `n`, or `msg` as `Err(String)` when missing or not a
/// string.
pub fn ReqStr<'a>(
	args:&'a [Value],

	n:usize,

	msg:&str,
) -> Result<&'a str, String> {

	M!(args |> Key(n) |> Texted |> Require(msg))
}

/// Returns an owned copy of the string at `n`, or `msg` as `Err(String)`.
pub fn ReqString(args:&[Value], n:usize, msg:&str) -> Result<String, String> {

	ReqStr(args, n, msg).map(str::to_string)
}
