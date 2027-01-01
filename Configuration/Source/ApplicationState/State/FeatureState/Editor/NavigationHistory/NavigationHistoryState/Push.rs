//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Push: Push

#[cfg(not(feature = "ReactorNavigation"))]
impl NavigationHistoryNavigationHistoryStateRow {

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

#[cfg(feature = "ReactorNavigation")]
impl NavigationHistoryNavigationHistoryStateRow {

	/// Push a URI onto the navigation stack. Truncates any forward history
	/// beyond the current index.
	///
	/// # Reactor mode
	///
	/// Under `ReactorNavigation` this is an `async fn`: it sends a typed `Push`
	/// command to the owning navigation-history reactor and awaits the reply
	/// sent after the new immutable snapshot is published. The default-mode
	/// signature is the synchronous locked mutation.
	pub async fn Push(&self, URI:String) { self.Handle.Push(URI).await; }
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
