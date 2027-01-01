//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::GoBack: GoBack

#[cfg(not(feature = "ReactorNavigation"))]
impl NavigationHistoryNavigationHistoryStateRow {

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

#[cfg(feature = "ReactorNavigation")]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Decrement the history index (go back). Returns the URI now active, or
	/// `None` if already at the beginning.
	///
	/// # Reactor mode
	///
	/// Under `ReactorNavigation` this is an `async fn`: it sends a typed
	/// `GoBack` command to the owning navigation-history reactor and awaits the
	/// reply carrying the URI now active after the new immutable snapshot is
	/// published. The default-mode signature is the synchronous locked
	/// mutation.
	pub async fn GoBack(&self) -> Option<String> { self.Handle.GoBack().await }
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow;

#[cfg(not(feature = "ReactorNavigation"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorNavigation"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorNavigation"))]
use crate::{
	ApplicationState::State::FeatureState::Editor::NavigationHistory::{
		History::NavigationHistoryHistory as History,
	},
	dev_log,
};
