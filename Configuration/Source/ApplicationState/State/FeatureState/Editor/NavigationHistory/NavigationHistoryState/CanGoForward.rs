//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::CanGoForward: CanGoForward

#[cfg(not(feature = "ReactorNavigation"))]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Returns `true` if there is a next location to navigate to.
	pub fn CanGoForward(&self) -> bool {
		let History = self.Inner.lock();

		!History.Stack.is_empty() && History.Index + 1 < History.Stack.len()
	}
}

#[cfg(feature = "ReactorNavigation")]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Returns `true` if there is a next location to navigate to.
	///
	/// Reactor mode: synchronous read of the latest immutable snapshot, with no
	/// mutex.
	pub fn CanGoForward(&self) -> bool {
		self.Handle.Read(|Snapshot| {
			!Snapshot.Stack.is_empty()

				&& Snapshot.Index + 1 < Snapshot.Stack.len()
		})
	}
}

#[cfg(not(feature = "ReactorNavigation"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorNavigation"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow,
	dev_log,
};

#[cfg(not(feature = "ReactorNavigation"))]
use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::History::NavigationHistoryHistory as History;
