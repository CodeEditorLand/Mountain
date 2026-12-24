//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::ImplDefault: ImplDefault

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::Struct;

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[TreeViewState] Initializing default tree view state..."
		);

		Self { ActiveTreeViews:Arc::new(BBTreeMap::new()) }
	}
}
