//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::AddOrUpdate: AddOrUpdate

impl SurfaceTreeViews {
	/// Adds or updates a tree view.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn AddOrUpdate(&self, id: String, tree_view: TreeViewStateDTO) {
		let _ = self.ActiveTreeViews.insert(id, tree_view);

		dev_log!("extensions", "[TreeViewState] Tree view added/updated");
	}

	/// Adds or updates a tree view through the owning reactor.
	///
	/// # Reactor mode
	///
	/// Under `ReactorSurfaceState` this is an `async fn` that awaits the typed
	/// `AddOrUpdate` command's reply after the new snapshot is published. The
	/// default mode signature is the synchronous map insert.
	#[cfg(feature = "ReactorSurfaceState")]
	pub async fn AddOrUpdate(&self, id: String, tree_view: TreeViewStateDTO) {
		self.ActiveTreeViews.AddOrUpdate(id, tree_view).await;

		dev_log!("extensions", "[TreeViewState] Tree view added/updated");
	}
}

use std::sync::Arc;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::SurfaceTreeViews,
	},
	dev_log,
};
