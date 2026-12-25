//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::ClearDecoration: ClearDecoration

impl Struct {
	/// Remove the decoration for a URI.
	pub fn ClearDecoration(&self, URI:&str) {
		self.Entries.remove(URI);

		dev_log!(
			"decorations",
			"[DecorationsState] Decoration cleared for: {}",
			URI
		);
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;
