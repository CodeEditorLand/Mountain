//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Get: Get

use std::sync::OnceLock;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;

/// Returns the stored metadata object for `ID`, if any.
pub fn Fn(ID:&str) -> Option<Value> {
	Store().lock().read(ID, |_, Stored| Stored.clone())
}
