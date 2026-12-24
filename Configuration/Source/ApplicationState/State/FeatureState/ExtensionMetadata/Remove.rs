//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Remove: Remove

/// Drops the stored metadata object for `ID`; returns whether it existed.
pub fn Fn(ID:&str) -> bool {
	Store().lock().remove(&ID.to_string()).is_some()
}

use std::sync::OnceLock;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;
use crate::ApplicationState::State::FeatureState::ExtensionMetadata::Store::Fn as Store;
