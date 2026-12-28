//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::GetAll: GetAll

impl Struct {

	/// Gets all active tree views.
	#[cfg(not(feature = "ReactorSurfaceState"))]
	pub fn GetAll(&self) -> HashMap<String, TreeViewStateDTO> {
		self.ActiveTreeViews.range_cloned::<String, _>(..).collect()
	}

	/// Gets all active tree views from the latest immutable snapshot.
	#[cfg(feature = "ReactorSurfaceState")]
	pub fn GetAll(&self) -> HashMap<String, TreeViewStateDTO> {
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO,
		State::FeatureState::Surface::TreeViews::Struct,
	},
	dev_log,
};
