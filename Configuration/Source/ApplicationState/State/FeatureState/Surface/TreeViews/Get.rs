//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Get: Get

impl Struct {
	/// Gets a tree view by its ID.
	pub fn Get(&self, id:&str) -> Option<TreeViewStateDTO> {
		self.ActiveTreeViews.read(id, |_, View| View.clone())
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
