//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Contains: Contains

impl SurfaceTreeViews {

	/// Checks if a tree view exists.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveTreeViews.contains_key(id)
	}

	/// Checks if a tree view exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveTreeViews.Read(|Views| Views.contains_key(id))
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
