//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata: process-local extension metadata overrides
//!
//! ## Contract
//!
//! - `Merge(<id>, <metadata>) -> Value`: merges every field of the metadata
//!   object into the stored object for the extension id (creating the entry
//!   when missing) and returns the merged object.
//! - `Get(<id>) -> Option<Value>`: returns the stored metadata object for the
//!   extension id, if any.
//! - `Remove(<id>) -> bool`: drops the stored metadata object for the extension
//!   id, returning whether an entry existed.
//! - `Clear() -> usize`: drops every stored metadata object, returning how many
//!   entries were removed.
//! - `MUST` keep the store process-local, keyed by extension id, in a
//!   `OnceLock` behind a mutex.
//!
//! ## Limits
//!
//! - Nothing is persisted to disk: the extension scanner owns no memento or
//!   file for `pinned`, `preRelease`, `publisherId`, `uuid` or
//!   `installedTimestamp`, so every override is lost when the host exits.
//! - Merging is shallow: a nested object replaces the stored one whole.

use std::sync::OnceLock;

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::{Map, Value, json};

/// Metadata objects keyed by extension id (`publisher.name`).
static ExtensionMetadataStore:OnceLock<Mutex<BBTreeMap<String, Value>>> =
	OnceLock::new();

/// The process-local extension metadata store.
fn Store() -> &'static Mutex<BBTreeMap<String, Value>> {
	ExtensionMetadataStore.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// Merges every field of `Metadata` into the stored object for `ID` and
/// returns the merged object.
pub fn Merge(ID:&str, Metadata:&Map<String, Value>) -> Value {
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

/// Returns the stored metadata object for `ID`, if any.
pub fn Get(ID:&str) -> Option<Value> {
	Store().lock().read(ID, |_, Stored| Stored.clone())
}

/// Drops the stored metadata object for `ID`; returns whether it existed.
pub fn Remove(ID:&str) -> bool {
	Store().lock().remove(&ID.to_string()).is_some()
}

/// Drops every stored metadata object; returns how many were removed.
pub fn Clear() -> usize {
	let mut Guard = Store().lock();

	let mut Keys:Vec<String> = Vec::new();

	let _ = Guard.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		std::ops::ControlFlow::Continue(())
	});

	let mut Removed = 0usize;

	for Key in Keys {
		if Guard.remove(&Key).is_some() {
			Removed += 1;
		}
	}

	Removed
}
