//! # LibraryMountain::RPC::CocoonService::GenericRequest::Parameters: shape adapters
//!
//! ## Contract
//!
//! - `At(&Value, &str, usize) -> Option<&Value>`: reads an object field or a
//!   positional array element.
//! - `Text(&Value, &str, usize) -> String`: string at an object field or
//!   positional index (unwrapping `{ "value": ... }`); `""` when absent.
//! - `Flag(&Value, &str, usize) -> bool`: boolean at an object field or
//!   positional index; `false` when absent.
//! - `Uri(&Value) -> String`, `Uri_At(&Value, usize) -> String` and
//!   `Uri_Field(&Value, &str, usize) -> String`: URI text from a bare string,
//!   `{ "uri": ... }`, a VS Code `UriComponents` object (`scheme` + `path`), or
//!   a positional value.
//! - `Path(&Value) -> String`: filesystem path text from a bare string, `{
//!   "path": ... }`, or a positional URI.
//! - `Bytes(&Value, &str, usize) -> Vec<u8>`: bytes from an object field or
//!   positional index, accepting a number array, a base64 string, a `{
//!   "buffer": ... }` VSBuffer wrapper and a numeric-keyed object produced by
//!   `JSON.stringify(Uint8Array)`.
//! - `MUST` accept both the object shape and the positional-array shape; the
//!   object shape keeps its original meaning.
//!
//! ## Limits
//!
//! - Does not validate URIs or paths; a non-`file` scheme is rendered as
//!   `scheme:path` (or `scheme://authority/path`).
//! - A base64 decoding failure becomes an empty byte vector.
//! - Only the first positional value is used for single-URI parameters.
//!
//! Because: Cocoon's Relay sends the MainThread positional argument array,
//! while the legacy GenericRequest callers send named object fields.

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

/// Returns the value at object field `Key` or positional array index `Index`.
pub fn At<'a>(Params:&'a Value, Key:&str, Index:usize) -> Option<&'a Value> {
	match Params {
		Value::Object(Map) => Map.get(Key),

		Value::Array(Items) => Items.get(Index),

		_ => None,
	}
}

/// Returns the string at object field `Key` or positional index `Index`.
pub fn Text(Params:&Value, Key:&str, Index:usize) -> String {
	At(Params, Key, Index)
		.and_then(|Each| Each.get("value").or(Some(Each)))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
}

/// Returns the boolean at object field `Key` or positional index `Index`.
pub fn Flag(Params:&Value, Key:&str, Index:usize) -> bool {
	At(Params, Key, Index).and_then(Value::as_bool).unwrap_or(false)
}

/// Converts a raw value to URI text.
fn Uri_Value(Raw:Option<&Value>) -> String {
	match Raw {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Object(Map)) => {
			if let Some(Uri) = Map.get("uri") {
				let Nested = Uri_Value(Some(Uri));

				if !Nested.is_empty() {
					return Nested;
				}
			}

			if let Some(Text) = Map.get("value").and_then(Value::as_str) {
				return Text.to_string();
			}

			if let Some(Scheme) = Map.get("scheme").and_then(Value::as_str) {
				let Path =
					Map.get("path").and_then(Value::as_str).unwrap_or("");

				if Scheme == "file" {
					return Path.to_string();
				}

				let Authority =
					Map.get("authority").and_then(Value::as_str).unwrap_or("");

				if Authority.is_empty() {
					return format!("{}:{}", Scheme, Path);
				}

				return format!("{}://{}{}", Scheme, Authority, Path);
			}

			String::new()
		},

		_ => String::new(),
	}
}

/// Returns the URI text of `Params` (bare string, `{uri}`, or first
/// positional).
pub fn Uri(Params:&Value) -> String {
	match Params {
		Value::Array(Items) => Uri_Value(Items.first()),

		_ => Uri_Value(Some(Params)),
	}
}

/// Returns the URI text at positional index `Index`.
pub fn Uri_At(Params:&Value, Index:usize) -> String {
	match Params {
		Value::Array(Items) => Uri_Value(Items.get(Index)),

		_ => String::new(),
	}
}

/// Returns the URI text at object field `Key` or positional index `Index`.
pub fn Uri_Field(Params:&Value, Key:&str, Index:usize) -> String {
	match Params {
		Value::Array(_) => Uri_At(Params, Index),

		Value::Object(Map) => Uri_Value(Map.get(Key)),

		Value::String(Text) => Text.clone(),

		_ => String::new(),
	}
}

/// Returns the filesystem path text of `Params` (bare string, `{path}`, or a
/// positional URI).
pub fn Path(Params:&Value) -> String {
	match Params {
		Value::Array(_) => Uri(Params),

		Value::String(Text) => Text.clone(),

		Value::Object(Map) => {
			match Map.get("path") {
				Some(Value::String(Text)) => Text.clone(),

				Some(Other) => Uri_Value(Some(Other)),

				None => String::new(),
			}
		},

		_ => String::new(),
	}
}

/// Returns the bytes at object field `Key` or positional index `Index`.
pub fn Bytes(Params:&Value, Key:&str, Index:usize) -> Vec<u8> {
	Byte_Value(At(Params, Key, Index))
}

/// Converts a raw value to bytes.
fn Byte_Value(Raw:Option<&Value>) -> Vec<u8> {
	match Raw {
		Some(Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_u64().map(|Number| Number as u8))
				.collect()
		},

		Some(Value::Object(Map)) => {
			if let Some(Inner) = Map.get("buffer").or_else(|| Map.get("data")) {
				return Byte_Value(Some(Inner));
			}

			let mut Pairs:Vec<(usize, u8)> = Map
				.iter()
				.filter_map(|(Key, Each)| {
					Key.parse::<usize>().ok().and_then(|Index| {
						Each.as_u64().map(|Number| (Index, Number as u8))
					})
				})
				.collect();

			Pairs.sort_by_key(|(Index, _)| *Index);

			Pairs.into_iter().map(|(_, Byte)| Byte).collect()
		},

		Some(Value::String(Text)) => STANDARD.decode(Text).unwrap_or_default(),

		_ => Vec::new(),
	}
}
