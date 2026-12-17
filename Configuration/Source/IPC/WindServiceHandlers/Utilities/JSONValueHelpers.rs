//! # Mountain::IPC::WindServiceHandlers::Utilities::JSONValueHelpers
//!
//! ## What this is
//!
//! Shared serde-`Value` coercers: `Fn` extracts a string from a raw JSON string
//! or a `URIComponents` object (`external`/`path`), and the `arg_*`/`req_*`
//! family extracts typed scalars from Wind handler argument lists at a position
//! with defaults (`arg_u64_or`, `arg_string_or`, `arg_bool_true`) or required
//! messages (`req_str`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: missing or mistyped values fall back to defaults or
//!   the caller's error message.

use serde_json::Value;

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

pub fn arg_str(args:&[Value], n:usize) -> &str {
	M!(args |> Key(n) |> Texted |> Or(""))
}

pub fn arg_string(args:&[Value], n:usize) -> String {
	M!(args |> Key(n) |> Texted |> Or("") |> Genic)
}

pub fn arg_string_or(args:&[Value], n:usize, default:&str) -> String {
	M!(args |> Key(n) |> Texted |> Or(default) |> Genic)
}

pub fn arg_val(args:&[Value], n:usize) -> Value {
	M!(args |> Key(n) |> Clone |> Null)
}

pub fn arg_u64(args:&[Value], n:usize) -> u64 {
	M!(args |> Key(n) |> Numbered |> Or(0))
}

pub fn arg_u64_or(args:&[Value], n:usize, default:u64) -> u64 {
	M!(args |> Key(n) |> Numbered |> Or(default))
}

pub fn arg_i64(args:&[Value], n:usize) -> i64 { M!(Int(args, n, 0)) }

pub fn arg_f64(args:&[Value], n:usize) -> f64 { M!(Float(args, n, 0.0)) }

pub fn arg_bool(args:&[Value], n:usize) -> bool {
	M!(args |> Key(n) |> Flagged |> Or(false))
}

pub fn arg_bool_true(args:&[Value], n:usize) -> bool {
	M!(args |> Key(n) |> Flagged |> Or(true))
}

pub fn req_str<'a>(
	args:&'a [Value],

	n:usize,

	msg:&str,
) -> Result<&'a str, String> {
	M!(args |> Key(n) |> Texted |> Require(msg))
}

pub fn req_string(args:&[Value], n:usize, msg:&str) -> Result<String, String> {
	req_str(args, n, msg).map(str::to_string)
}
