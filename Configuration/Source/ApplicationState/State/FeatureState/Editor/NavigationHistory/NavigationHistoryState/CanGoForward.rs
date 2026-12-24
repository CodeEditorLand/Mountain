//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::CanGoForward: CanGoForward

impl Struct {
	/// Returns `true` if there is a next location to navigate to.
	pub fn CanGoForward(&self) -> bool {
		let History = self.Inner.lock();

		!History.Stack.is_empty() && History.Index + 1 < History.Stack.len()
	}
}

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;
