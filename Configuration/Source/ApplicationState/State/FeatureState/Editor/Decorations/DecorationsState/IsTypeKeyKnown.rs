//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::IsTypeKeyKnown: IsTypeKeyKnown

impl Struct {
	/// Check if a decoration type key is already registered.
	pub fn IsTypeKeyKnown(&self, Key:&str) -> bool {
		self.KnownTypeKeys.lock().contains(Key)
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;
