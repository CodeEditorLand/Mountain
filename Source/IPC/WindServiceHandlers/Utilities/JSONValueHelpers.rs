//! Serde-Value helpers shared across Wind handlers. `v_str` (`Fn`) extracts a
//! string from either a raw JSON string or a VS Code `URIComponents` object
//! (`external` / `path` field). The `arg_*` family extracts typed scalars
//! from `&[Value]` (Wind handler argument lists) at a given position index.
//! Any new cross-cutting coercer for both shapes belongs here.

use serde_json::Value;

use Factory::T;

use crate::Template::M;

pub fn Fn(Value:&Value) -> Option<String> {
	match Value.as_str() {
		Some(s) => {
			return Some(s.to_string());
		},

		None => {},
	}

	match Value.as_object() {
		Some(Object) => {
			match Object.get("external").and_then(|V| V.as_str()) {
				Some(s) => {
					return Some(s.to_string());
				},

				None => {},
			}

			match Object.get("path").and_then(|V| V.as_str()) {
				Some(s) => {
					return Some(s.to_string());
				},

				None => {},
			}
		},

		None => {},
	}

	None
}

pub fn arg_str(args:&[Value], n:usize) -> &str {
	T!(Texted(args, n, ""))
}

pub fn arg_string(args:&[Value], n:usize) -> String {
	T!(Owned(args, n, ""))
}

pub fn arg_string_or(args:&[Value], n:usize, default:&str) -> String {
	T!(Owned(args, n, default))
}

pub fn arg_val(args:&[Value], n:usize) -> Value {
	T!(Valued(args, n))
}

pub fn arg_u64(args:&[Value], n:usize) -> u64 {
	T!(Numbered(args, n, 0))
}

pub fn arg_u64_or(args:&[Value], n:usize, default:u64) -> u64 {
	T!(Numbered(args, n, default))
}

pub fn arg_i64(args:&[Value], n:usize) -> i64 {
	M!(Int(args, n, 0))
}

pub fn arg_f64(args:&[Value], n:usize) -> f64 {
	M!(Float(args, n, 0.0))
}

pub fn arg_bool(args:&[Value], n:usize) -> bool {
	T!(args |> Key(n) |> Flagged |> Or(false))
}

pub fn arg_bool_true(args:&[Value], n:usize) -> bool {
	T!(args |> Key(n) |> Flagged |> Or(true))
}

pub fn req_str<'a>(
	args:&'a [Value],

	n:usize,

	msg:&str,
) -> Result<&'a str, String> {
	T!(args |> Key(n) |> Texted |> Require(msg))
}

pub fn req_string(args:&[Value], n:usize, msg:&str) -> Result<String, String> {
	req_str(args, n, msg).map(str::to_string)
}
