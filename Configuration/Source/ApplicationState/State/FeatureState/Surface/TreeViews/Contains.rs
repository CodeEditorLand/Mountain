//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Contains: Contains

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::Struct;

impl Struct {
	/// Checks if a tree view exists.
	pub fn Contains(&self, id:&str) -> bool {
		self.ActiveTreeViews.contains_key(id)
	}
}
