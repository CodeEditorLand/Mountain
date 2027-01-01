//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::ExtensionMetadataStore: ExtensionMetadataStore

/// Metadata objects keyed by extension id (`publisher.name`).
///
/// Default mode: the process-global mutex-guarded map.
#[cfg(not(feature = "ReactorExtensionMetadata"))]
pub(crate) static Const:OnceLock<Mutex<BBTreeMap<String, Value>>> =
	OnceLock::new();

/// Metadata reactor handle shared by every caller in the process.
///
/// Reactor mode: constructing a `Handle` only builds an empty `Latest`
/// snapshot and spawns nothing, so this `OnceLock` can be initialized outside
/// a Tokio runtime. The actor starts lazily on the first async command.
#[cfg(feature = "ReactorExtensionMetadata")]
pub(crate) static Const:OnceLock<
	crate::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Handle::Handle,

> = OnceLock::new();

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::{Map, Value, json};
