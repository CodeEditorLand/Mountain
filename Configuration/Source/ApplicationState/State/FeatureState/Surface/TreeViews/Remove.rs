//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Remove: Remove

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::Struct;

impl Struct {
	/// Removes a tree view by its ID.
	pub fn Remove(&self, id:&str) {
		self.ActiveTreeViews.remove(id);

		dev_log!("extensions", "[TreeViewState] Tree view removed: {}", id);
	}
}
