//! # LibraryMountain::ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::SetValueRecursive: SetValueRecursive

impl WorkspaceMergedConfigurationStateDTO {
	/// Recursively navigates and sets values in nested structure.
	pub(crate) fn SetValueRecursive(
		Data: &mut Value,

		Keys: &[&str],

		Index: usize,

		Value: Value,
	) {
		if !Data.is_object() {
			// A scalar/array intermediate node cannot hold a child key;
			// replace it with a fresh object, matching `SetDottedValue`.
			*Data = Value::Object(serde_json::Map::new());
		}

		let Some(Map) = Data.as_object_mut() else {
			return;
		};

		let Key = Keys[Index];

		if Index == Keys.len() - 1 {
			// At the final segment, insert the value under its parent key;
			// replacing the parent node would drop the key itself.
			Map.insert(Key.to_string(), Value);

			return;
		}

		// Get or create the nested object for the next segment.
		let Nested = Map
			.entry(Key.to_string())
			.or_insert_with(|| Value::Object(serde_json::Map::new()));

		if !Nested.is_object() {
			*Nested = Value::Object(serde_json::Map::new());
		}

		Self::SetValueRecursive(Nested, Keys, Index + 1, Value);
	}
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO,
	dev_log,
};
