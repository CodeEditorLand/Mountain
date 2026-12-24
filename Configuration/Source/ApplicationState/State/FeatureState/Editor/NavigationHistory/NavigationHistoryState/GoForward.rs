//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::GoForward: GoForward

use std::sync::Arc;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::Struct as History;

impl Struct {
	/// Increment the history index (go forward). Returns the URI now active,
	/// or `None` if already at the end.
	pub fn GoForward(&self) -> Option<String> {
		let (Index, URI) = {
			let mut History = self.Inner.lock();

			if History.Stack.is_empty()
				|| History.Index + 1 >= History.Stack.len()
			{
				return None;
			}

			History.Index += 1;

			(History.Index, History.Stack.get(History.Index).cloned())
		};

		dev_log!(
			"history",
			"[NavigationHistoryState] GoForward → index={} uri={:?}",
			Index,
			URI
		);

		URI
	}
}
