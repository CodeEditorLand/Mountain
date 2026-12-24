//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::ExtensionMetadataStore: ExtensionMetadataStore

use std::sync::OnceLock;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Map;
use serde_json::Value;
use serde_json::json;

/// Metadata objects keyed by extension id (`publisher.name`).
pub(super) static Const:OnceLock<Mutex<BBTreeMap<String, Value>>> =
	OnceLock::new();
