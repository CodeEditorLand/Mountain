//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Clear: Clear

#[cfg(not(feature = "ReactorNavigation"))]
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

#[cfg(feature = "ReactorNavigation")]
impl Struct {

	/// Clear the entire navigation stack.
	///
	/// # Reactor mode
	///
	/// Under `ReactorNavigation` this is an `async fn`: it sends a typed
	/// `Clear` command to the owning navigation-history reactor and awaits the
	/// reply sent after the new immutable snapshot is published. The
	/// default-mode signature is the synchronous locked mutation.
	pub async fn Clear(&self) { self.Handle.Clear().await; }
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::Struct;

#[cfg(not(feature = "ReactorNavigation"))]
use std::sync::Arc;

#[cfg(not(feature = "ReactorNavigation"))]
use parking_lot::Mutex;

#[cfg(not(feature = "ReactorNavigation"))]
use crate::{
	ApplicationState::State::FeatureState::Editor::NavigationHistory::{
		History::Struct as History,
	},
	dev_log,
};
