//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Get: Get

impl SurfaceTreeViews {

	/// Gets a tree view by its ID.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Get(&self, id:&str) -> Option<TreeViewStateDTO> {
		self.ActiveTreeViews.read(id, |_, View| View.clone())
	}

	/// Gets a tree view by its ID from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Get(&self, id:&str) -> Option<TreeViewStateDTO> {
		self.ActiveTreeViews
			.Read(|Views| Views.get(id).map(|View| (**View).clone()))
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
