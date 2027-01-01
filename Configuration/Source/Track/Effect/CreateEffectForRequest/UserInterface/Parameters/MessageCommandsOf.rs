//! # LibraryMountain::Track::Effect::CreateEffectForRequest::UserInterface::Parameters::MessageCommandsOf: message-commands reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Vec<Value>`: reads the optional actions list from a message
//!   payload: the named Relay `commands` array or the positional index 3.
//!
//! ## Limits
//!
//! - Returns an empty list when the actions field is absent or not an array.

/// Reads the optional actions list from a message payload: the named Relay
/// `commands` array or the positional index 3.
pub(crate) fn Fn(Parameters:&Value) -> Vec<Value> {

	match Parameters {
		Value::Object(Object) => {
			Object
				.get("commands")
				.or_else(|| Object.get("items"))
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		_ => {
			Parameters
				.get(3)
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},
	}
}

use serde_json::Value;
