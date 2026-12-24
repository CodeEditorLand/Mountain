//! # LibraryMountain::IPC::WindServiceHandlers::Workspace::ManagedSettings::Normalize::Entry::Raw: raw managed settings object
//!

use serde_json::{Value, json};

/// The raw document when it is a JSON object, otherwise `{}`.
pub fn Fn(Value:&Value) -> Value {
	match Value.is_object() {
		true => Value.clone(),

		false => json!({}),
	}
}
