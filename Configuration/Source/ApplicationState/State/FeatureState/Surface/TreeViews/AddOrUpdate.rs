//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::AddOrUpdate: AddOrUpdate

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::Struct;

impl Struct {
	/// Adds or updates a tree view.
	pub fn AddOrUpdate(&self, id:String, tree_view:TreeViewStateDTO) {
		let _ = self.ActiveTreeViews.insert(id, tree_view);

		dev_log!("extensions", "[TreeViewState] Tree view added/updated");
	}
}
