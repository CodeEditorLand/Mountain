//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::GetStack: GetStack

#[cfg(not(feature = "ReactorNavigation"))]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Return all URIs in the stack (oldest first).
	pub fn GetStack(&self) -> Vec<String> { self.Inner.lock().Stack.clone() }
}

#[cfg(feature = "ReactorNavigation")]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Return all URIs in the stack (oldest first).
	///
	/// Reactor mode: synchronous clone of the stack from the latest immutable
	/// snapshot, with no mutex. The returned vector is owned, so mutating it
	/// cannot change the published snapshot.
	pub fn GetStack(&self) -> Vec<String> {
		self.Handle.Read(|Snapshot| Snapshot.Stack.clone())
	}
}

use std::sync::Arc;

use parking_lot::Mutex;

use crate::dev_log;

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow;
