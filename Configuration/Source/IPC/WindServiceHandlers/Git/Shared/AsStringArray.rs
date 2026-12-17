//! # Mountain::IPC::WindServiceHandlers::Git::Shared::AsStringArray
//!
//! ## What this is
//!
//! Converts a JSON array value to `Vec<String>`, keeping only string
//! elements.
//!
//! ## What it refuses
//!
//! - Non-array values: yields an empty vector; non-string elements are
//!   dropped.

use serde_json::Value;

pub fn Fn(Value:&Value) -> Vec<String> {
	M!(Value
		.as_array()
		.map(|Arr| {
			Arr.iter().filter_map(|V| V.as_str().map(str::to_string)).collect()
		})
		|> Default)
}
