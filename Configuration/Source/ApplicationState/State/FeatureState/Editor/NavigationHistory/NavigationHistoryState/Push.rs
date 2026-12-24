//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Push: Push

impl Struct {
	/// Push a URI onto the navigation stack. Truncates any forward history
	/// beyond the current index.
	pub fn Push(&self, URI:String) {
		let Index = {
			let mut History = self.Inner.lock();

			// Truncate forward history.
			let NewIndex = History.Index + 1;

			History.Stack.truncate(NewIndex);

			History.Stack.push(URI.clone());

			History.Index = History.Stack.len() - 1;

			History.Index
		};

		dev_log!(
			"history",
			"[NavigationHistoryState] Push uri={} index={}",
			URI,
			Index
		);
	}
}

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;
