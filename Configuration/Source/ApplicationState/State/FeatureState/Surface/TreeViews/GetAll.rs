//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::GetAll: GetAll

impl SurfaceTreeViews {

	/// Gets all active tree views.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetAll(&self) -> BBTreeMap<String, TreeViewStateDTO> {
		self.ActiveTreeViews.range_cloned::<String, _>(..).collect()
	}

	/// Gets all active tree views from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetAll(&self) -> BBTreeMap<String, TreeViewStateDTO> {
		self.ActiveTreeViews.Read(|Views| {
			Views
				.iter()
				.map(|(Identifier, View)| {
					(Identifier.clone(), (**View).clone())
				})
				.collect()
		})
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::SurfaceTreeViewStateDTO as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::SurfaceTreeViews,
	},
	dev_log,
};
