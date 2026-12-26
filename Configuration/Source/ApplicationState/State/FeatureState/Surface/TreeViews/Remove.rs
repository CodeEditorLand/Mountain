//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Remove: Remove

impl Struct {

	/// Removes a tree view by its ID.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Remove(&self, id:&str) {
		self.ActiveTreeViews.remove(id);

		dev_log!("extensions", "[TreeViewState] Tree view removed: {}", id);
	}

	/// Removes a tree view by its ID through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that awaits the typed
	/// `Remove` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map removal.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn Remove(&self, id:&str) {
		self.ActiveTreeViews.Remove(id).await;

		dev_log!("extensions", "[TreeViewState] Tree view removed: {}", id);
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::Struct,
	},
	dev_log,
};
