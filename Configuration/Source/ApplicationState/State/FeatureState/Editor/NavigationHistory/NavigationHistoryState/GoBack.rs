//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::GoBack: GoBack

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;

impl Struct {
	/// Decrement the history index (go back). Returns the URI now active, or
	/// `None` if already at the beginning.
	pub fn GoBack(&self) -> Option<String> {
		let (Index, URI) = {
			let mut History = self.Inner.lock();

			if History.Stack.is_empty() || History.Index == 0 {
				return None;
			}

			History.Index -= 1;

			(History.Index, History.Stack.get(History.Index).cloned())
		};

		dev_log!(
			"history",
			"[NavigationHistoryState] GoBack → index={} uri={:?}",
			Index,
			URI
		);

		URI
	}
}
