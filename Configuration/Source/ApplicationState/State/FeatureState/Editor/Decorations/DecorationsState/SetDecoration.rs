//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::SetDecoration: SetDecoration

impl Struct {
	/// Store or overwrite the decoration for a URI.
	pub fn SetDecoration(&self, URI:&str, Decoration:Value) {
		let _ = self.Entries.insert(URI.to_owned(), Decoration);

		dev_log!(
			"decorations",
			"[DecorationsState] Decoration set for: {}",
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
