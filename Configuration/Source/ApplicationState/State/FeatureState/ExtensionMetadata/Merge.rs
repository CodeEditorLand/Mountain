//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Merge: Merge

/// Merges every field of `Metadata` into the stored object for `ID` and
/// returns the merged object.
///
/// Default mode only: synchronous in-place merge under the process-global
/// mutex.
#[cfg(not(feature = "ReactorExtensionMetadata"))]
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

/// Merges every field of `Metadata` into the stored object for `ID` and
/// returns the merged object.
///
/// # Reactor mode
///
/// Under `ReactorExtensionMetadata` this is an `async fn`: it sends the typed
/// `Merge` command to the process-global metadata reactor, which merges into
/// its owned map, publishes a new immutable snapshot and replies with the
/// merged object. The default mode signature is synchronous.
#[cfg(feature = "ReactorExtensionMetadata")]
pub async fn Fn(ID:&str, Metadata:&Map<String, Value>) -> Value {

	match Store().Merge(ID, Metadata).await {
		Some(Merged) => Merged,

		None => {
			dev_log!(
				"extensions",

				"warn: [ExtensionMetadata] metadata reactor is not accepting \
				 commands; merge skipped"
			);

			Value::Object(Metadata.clone())
		},
	}
}

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;

#[cfg(feature = "ReactorExtensionMetadata")]
use crate::dev_log;
