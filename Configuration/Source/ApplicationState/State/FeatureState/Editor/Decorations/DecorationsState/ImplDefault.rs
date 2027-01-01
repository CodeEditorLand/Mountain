//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDecorations"))]
impl Default for DecorationsDecorationsState {

	fn default() -> Self {
		dev_log!(
			"decorations",

			"[DecorationsState] Initializing default decorations state..."
		);

		Self {
			Entries:Arc::new(BBTreeMap::new()),

			KnownTypeKeys:Arc::new(
				Mutex::new(bbtree::unsync::BBTreeSet::new()),
			),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorDecorations` mode: each aggregate gets its own handle with an
/// initial empty snapshot. No task is spawned here, so `default()` stays valid
/// outside a Tokio runtime; each actor starts lazily on that aggregate's first
/// async write.
#[cfg(feature = "ReactorDecorations")]
impl Default for DecorationsDecorationsState {

	fn default() -> Self {
		dev_log!(
			"decorations",

			"[DecorationsState] Initializing default decorations state..."
		);

		Self {
			Entries:super::Reactor::EntryHandle::Handle::new(),

			KnownTypeKeys:super::Reactor::TypeKeyHandle::Handle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}


use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState;

