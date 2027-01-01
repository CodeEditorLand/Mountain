//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Terminal::Create::WithExtHostTerminalID: ext host terminal id injector
//!
//! ## Contract
//!
//! - `Fn(Value, Option<String>) -> Value`: injects `extHostTerminalId` into a
//!   launch-config object for the provider.
//!
//! ## Limits
//!
//! - Does not overwrite a non-object launch config with anything but a
//!   `name`-only object or an empty object.

/// Injects `extHostTerminalId` into a launch-config object for the provider.
pub(crate) fn Fn(Options: Value, ExtHostTerminalID: Option<String>) -> Value {
	let mut Object: serde_json::Map<String, Value> = match Options {
		Value::Object(Map) => Map,

		Value::String(Name) => {
			let mut Map: serde_json::Map<String, Value> =
				serde_json::Map::new();

			Map.insert("name".to_string(), json!(Name));

			Map
		},

		_ => serde_json::Map::new(),
	};

	if let Some(ExtHostTerminalID) = ExtHostTerminalID {
		if !ExtHostTerminalID.is_empty() {
			Object.insert(
				"extHostTerminalId".to_string(),
				json!(ExtHostTerminalID),
			);
		}
	}

	Value::Object(Object)
}

use serde_json::{Value, json};
