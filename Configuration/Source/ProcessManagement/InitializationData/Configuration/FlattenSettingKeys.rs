//! # LibraryMountain::ProcessManagement::InitializationData::Configuration::FlattenSettingKeys: dotted leaf keys
//!
//! ## Contract
//!
//! - `Fn(<Prefix>, <Entry>, <Out>)`: flattens one setting entry into dotted
//!   leaf keys, appending to `Out` without duplicates.
//!
//! ## Limits
//!
//! - Skips an empty prefix; an empty object contributes no key.

use serde_json::Value;

/// Flattens one setting entry into dotted leaf keys, appending to `Out`.
pub(in super::super) fn Fn(Prefix:&str, Entry:&Value, Out:&mut Vec<String>) {
	match Entry.as_object() {
		Some(Object) if !Object.is_empty() => {
			for (Key, Child) in Object {
				super::FlattenSettingKeys::Fn(
					&format!("{}.{}", Prefix, Key),
					Child,
					Out,
				);
			}
		},

		_ => {
			if !Prefix.is_empty() && !Out.iter().any(|Each| Each == Prefix) {
				Out.push(Prefix.to_string());
			}
		},
	}
}
