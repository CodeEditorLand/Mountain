//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::IsTypeKeyKnown: IsTypeKeyKnown

impl DecorationsDecorationsState {
	/// Check if a decoration type key is already registered.
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn IsTypeKeyKnown(&self, Key: &str) -> bool {
		self.KnownTypeKeys.lock().contains(Key)
	}

	/// Check if a decoration type key is already registered in the latest
	/// immutable snapshot.
	#[cfg(feature = "ReactorDecorations")]
	pub fn IsTypeKeyKnown(&self, Key: &str) -> bool {
		self.KnownTypeKeys.contains(Key)
	}
}

use std::sync::Arc;


use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState;
