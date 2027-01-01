//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorSurfaceState"))]
impl Default for SurfaceTreeViews {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[TreeViewState] Initializing default tree view state..."
		);

		Self { ActiveTreeViews:Arc::new(BBTreeMap::new()) }
	}
}

/// `ReactorSurfaceState` mode: the handle starts with an empty snapshot and
/// spawns nothing, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write.
#[cfg(feature = "ReactorSurfaceState")]
impl Default for SurfaceTreeViews {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[TreeViewState] Initializing default tree view state..."
		);

		Self { ActiveTreeViews:super::Reactor::Handle::Handle::new() }
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::SurfaceTreeViews,
	},
	dev_log,
};
