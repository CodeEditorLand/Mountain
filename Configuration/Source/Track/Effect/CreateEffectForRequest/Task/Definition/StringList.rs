//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Definition::StringList: string array reader
//!
//! ## Contract
//!
//! - `Fn(Option<&Value>) -> Vec<String>`: reads an array of string or `{ value
//!   }` DTOs.
//!
//! ## Limits
//!
//! - Non-array values yield an empty list; unreadable items are skipped.

/// Reads an array of string or `{ value }` DTOs.
pub(super) fn Fn(Value:Option<&Value>) -> Vec<String> {

	Value
		.and_then(Value::as_array)
		.map(|Array| {
			Array
				.iter()
				.filter_map(|Item| super::StringValue::Fn(Some(Item)))
				.collect()
		})
		.unwrap_or_default()
}

use serde_json::Value;
