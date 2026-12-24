//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Clear: Clear

use std::sync::OnceLock;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;

/// Drops every stored metadata object; returns how many were removed.
pub fn Fn() -> usize {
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
