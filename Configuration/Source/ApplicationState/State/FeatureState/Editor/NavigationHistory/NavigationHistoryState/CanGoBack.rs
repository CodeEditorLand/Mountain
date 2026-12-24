//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::CanGoBack: CanGoBack

impl Struct {
	/// Returns `true` if there is a previous location to navigate to.
	pub fn CanGoBack(&self) -> bool {
		let History = self.Inner.lock();

		!History.Stack.is_empty() && History.Index > 0
	}
}

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;
