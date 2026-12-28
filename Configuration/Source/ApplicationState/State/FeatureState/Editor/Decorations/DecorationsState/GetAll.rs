//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::GetAll: GetAll

impl Struct {

	/// Return all stored decorations as a cloned map.
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn GetAll(&self) -> HashMap<String, Value> {
		self.Entries.range_cloned::<String, _>(..).collect()
	}

	/// Return all stored decorations as a cloned map from the latest immutable
	/// snapshot.
	#[cfg(feature = "ReactorDecorations")]
	pub fn GetAll(&self) -> HashMap<String, Value> {
		self.Entries.Read(|Entries| {
			Entries
				.iter()
				.map(|(URI, Decoration)| (URI.clone(), Decoration.clone()))
				.collect()
		})
	}
}

use std::collections::HashMap;

use std::sync::Arc;

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Struct;
