//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::Output::OutputChannelOf: output channel id reader
//!
//! ## Contract
//!
//! - `Fn(&Value) -> String`: reads the output-channel id from the named
//!   `channelId`/`channel` field or the first positional argument; returns `""`
//!   when absent.

/// Reads the output-channel id from the named `channelId`/`channel` field or
/// the first positional argument; returns `""` when absent.
pub fn Fn(Parameters:&Value) -> String {

	match Parameters {
		Value::Array(Items) => {
			Items.first().and_then(Value::as_str).unwrap_or("").to_string()
		},

		Value::Object(Object) => {
			Object
				.get("channelId")
				.or_else(|| Object.get("channel"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

use serde_json::Value;
