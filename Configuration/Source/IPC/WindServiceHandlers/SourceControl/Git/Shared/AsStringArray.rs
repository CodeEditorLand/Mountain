//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::AsStringArray: collect JSON strings
//!
//! ## Contract
//!
//! - `Fn(Value: &Value) -> Vec<String>`: converts a JSON array to a vector of
//!   its string elements, in order.
//! - Refuses a non-array input by returning an empty vector and drops
//!   non-string elements (mechanism: `as_array`/`filter_map` with `Default`).
//!
//! ## Limits
//!
//! - No error is reported for a wrong input shape; nested arrays are not
//!   flattened.

/// Returns the string elements of `<Value>` when it is an array.
pub fn Fn(Value:&Value) -> Vec<String> {

	M!(Value
		.as_array()
		.map(|Arr| {
			Arr.iter().filter_map(|V| V.as_str().map(str::to_string)).collect()
		})
		|> Default)
}

use serde_json::Value;
