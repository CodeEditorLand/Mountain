//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Merge: Merge

/// Merges every field of `Metadata` into the stored object for `ID` and
/// returns the merged object.
pub fn Fn(ID:&str, Metadata:&Map<String, Value>) -> Value {
	let mut Guard = Store().lock();

	let mut Merged =
		Guard.read(ID, |_, Stored| Stored.clone()).unwrap_or_else(|| json!({}));

	match Merged {
		Value::Object(ref mut Fields) => {
			for (Key, Entry) in Metadata {
				Fields.insert(Key.clone(), Entry.clone());
			}
		},

		_ => {
			Merged = Value::Object(Metadata.clone());
		},
	}

	let _ = Guard.insert(ID.to_string(), Merged.clone());

	Merged
}

use std::sync::OnceLock;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;
