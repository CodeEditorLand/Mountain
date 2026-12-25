//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"decorations",
			"[DecorationsState] Initializing default decorations state..."
		);

		Self {
			Entries:Arc::new(BBTreeMap::new()),

			KnownTypeKeys:Arc::new(
				Mutex::new(std::collections::HashSet::new()),
			),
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
