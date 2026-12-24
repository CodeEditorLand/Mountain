//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Clear: Clear

impl Struct {
	/// Clear the entire navigation stack.
	pub fn Clear(&self) {
		{
			let mut History = self.Inner.lock();

			History.Stack.clear();

			History.Index = 0;
		}

		dev_log!("history", "[NavigationHistoryState] Stack cleared");
	}
}

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;
