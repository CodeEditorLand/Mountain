//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Merge_Fields: Merge_Fields

/// Merges `Fields` into one map entry, creating it when missing.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn(
	Entries: &mut Map<String, Value>,

	Key: &str,

	Fields: &Map<String, Value>,
) -> Value {
	let mut Merged = Entries.get(Key).cloned().unwrap_or_else(|| json!({}));

	match Merged {
		Value::Object(ref mut Existing) => {
			for (Field, Each) in Fields {
				Existing.insert(Field.clone(), Each.clone());
			}
		},

		_ => {
			Merged = Value::Object(Fields.clone());
		},
	}

	Entries.insert(Key.to_string(), Merged.clone());

	Merged
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
