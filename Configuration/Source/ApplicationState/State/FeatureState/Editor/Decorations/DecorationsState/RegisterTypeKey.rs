//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::RegisterTypeKey: RegisterTypeKey

impl Struct {
	/// Mark a decoration type key as registered (lazy-register).
	pub fn RegisterTypeKey(&self, Key:&str) -> bool {
		let mut Guard = self.KnownTypeKeys.lock();

		if Guard.contains(Key) {
			false
		} else {
			Guard.insert(Key.to_owned());

			true
		}
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;
