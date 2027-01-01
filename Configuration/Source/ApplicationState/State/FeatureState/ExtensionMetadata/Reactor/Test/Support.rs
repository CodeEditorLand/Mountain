//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Test::Support: test helpers

use std::ops::ControlFlow;

use serde_json::{Map, Value};

use super::super::Snapshot::ReactorSnapshotTypeType as SnapshotMap;

/// Builds a metadata field map from a JSON object literal.
pub(super) fn Fields(Value: Value) -> Map<String, Value> {
	Value.as_object().expect("metadata object").clone()
}

/// Builds a one-field metadata map.
pub(super) fn Field(Key: &str, Entry: Value) -> Map<String, Value> {
	let mut Fields = Map::new();

	Fields.insert(Key.to_string(), Entry);

	Fields
}

/// Collects the keys of `Map` in scan (ascending) order.
pub(super) fn Keys(Map: &SnapshotMap) -> Vec<String> {
	let mut Keys = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, _| {
		Keys.push(Key.clone());

		ControlFlow::Continue(())
	});

	Keys
}

/// Collects `(key, value)` pairs of `Map` in scan (ascending) order.
pub(super) fn Entries(Map: &SnapshotMap) -> Vec<(String, Value)> {
	let mut Entries = Vec::new();

	let _ = Map.scan::<String, ()>(.., |Key, Stored| {
		Entries.push((Key.clone(), Stored.clone()));

		ControlFlow::Continue(())
	});

	Entries
}
