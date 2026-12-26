//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Registration::RegisteredCommandIDsOf: registered command-id reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Vec<String>`: reads the command ids from a
//!   `$registerCommand` payload: an object (or the first element of an array
//!   when it is an object) carrying `commands: [{ id | commandId }]` or a
//!   single `id`/`commandId`, or a positional string list.
//!
//! ## Limits
//!
//! - Returns an empty list for any other shape.

/// Reads the command ids from a `$registerCommand` payload: an object (or the
/// first element of an array when it is an object) carrying `commands:
/// [{ id | commandId }]` or a single `id`/`commandId`, or a positional string
/// list.
pub(crate) fn Fn(Parameters:&Value) -> Vec<String> {

	let Object = match Parameters {
		Value::Array(Items) => {
			match Items.first() {
				Some(Value::Object(Object)) => Some(Object),

				_ => {
					return Items
						.iter()
						.filter_map(Value::as_str)
						.map(str::to_string)
						.collect();
				},
			}
		},

		Value::Object(Object) => Some(Object),

		_ => None,
	};

	let Some(Object) = Object else {
		return Vec::new();
	};

	match Object.get("commands").and_then(Value::as_array) {
		Some(List) => {
			List.iter()
				.filter_map(|Entry| {
					Entry
						.get("id")
						.or_else(|| Entry.get("commandId"))
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.collect()
		},

		None => {
			Object
				.get("id")
				.or_else(|| Object.get("commandId"))
				.and_then(Value::as_str)
				.map(|ID| vec![ID.to_string()])
				.unwrap_or_default()
		},
	}
}

use serde_json::Value;
