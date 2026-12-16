//! Converts a JSON array value to `Vec<String>`.

use FactoryMacro::T;
use serde_json::Value;

pub fn Fn(Value:&Value) -> Vec<String> {
	T!(Value
		.as_array()
		.map(|Arr| {
			Arr.iter().filter_map(|V| V.as_str().map(str::to_string)).collect()
		})
		|> Default)
}
