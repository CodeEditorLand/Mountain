//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::GetDecoration: GetDecoration

impl Struct {

	/// Return the JSON decoration value for a URI, or `None` when not set.
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn GetDecoration(&self, URI:&str) -> Option<Value> {
		self.Entries.read(URI, |_, Decoration| Decoration.clone())
	}

	/// Return the JSON decoration value for a URI from the latest immutable
	/// snapshot, or `None` when not set.
	#[cfg(feature = "ReactorDecorations")]
	pub fn GetDecoration(&self, URI:&str) -> Option<Value> {
		self.Entries.Read(|Entries| Entries.get(URI).cloned())
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;
