//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Store: Store

/// The process-local extension metadata store.
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, Value>> {
	ExtensionMetadataStore.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Map;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::ExtensionMetadata::ExtensionMetadataStore::Const as ExtensionMetadataStore;
