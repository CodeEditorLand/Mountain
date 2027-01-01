//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::GetAll: GetAll

impl DecorationsDecorationsState {

	/// Return all stored decorations as a cloned map.
	#[cfg(not(feature = "ReactorDecorations"))]
	pub fn GetAll(&self) -> BBTreeMap<String, Value> {
		self.Entries.range_cloned::<String, _>(..).collect()
	}

	/// Return all stored decorations as a cloned map from the latest immutable
	/// snapshot.
	#[cfg(feature = "ReactorDecorations")]
	pub fn GetAll(&self) -> BBTreeMap<String, Value> {
		self.Entries.Read(|Entries| {
			Entries
				.iter()
				.map(|(URI, Decoration)| (URI.clone(), Decoration.clone()))
				.collect()
		})
	}
}


use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use parking_lot::Mutex;

use serde_json::Value;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState;
