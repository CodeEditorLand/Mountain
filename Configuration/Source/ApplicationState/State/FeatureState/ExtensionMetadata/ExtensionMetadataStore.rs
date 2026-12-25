//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::ExtensionMetadataStore: ExtensionMetadataStore

/// Metadata objects keyed by extension id (`publisher.name`).
pub(crate) static Const:OnceLock<Mutex<BBTreeMap<String, Value>>> =
	OnceLock::new();

use std::sync::OnceLock;

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::{Map, Value, json};
