//! # LibraryMountain::ApplicationState::State::FeatureState::ExtensionMetadata::Store: Store

/// The process-local extension metadata store.
///
/// Default mode: the mutex-guarded map behind the `OnceLock`.
#[cfg(not(feature = "ReactorExtensionMetadata"))]
pub(crate) fn Fn() -> &'static Mutex<BBTreeMap<String, Value>> {

	ExtensionMetadataStore.get_or_init(|| Mutex::new(BBTreeMap::new()))
}

/// The process-local extension metadata store.
///
/// Reactor mode: the one handle shared by every caller in the process. The
/// first call builds the empty snapshot without spawning a task, so it is safe
/// outside a Tokio runtime; the actor starts lazily on the first async command.
#[cfg(feature = "ReactorExtensionMetadata")]
pub(crate) fn Fn() -> &'static crate::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Handle::Handle
{

	ExtensionMetadataStore.get_or_init(
		crate::ApplicationState::State::FeatureState::ExtensionMetadata::Reactor::Handle::Handle::new,
	)
}

use std::sync::OnceLock;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Map;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::ExtensionMetadata::ExtensionMetadataStore::Const as ExtensionMetadataStore;
