//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Clear: Clear

impl Struct {
	/// Clears all active tree views.
	pub fn Clear(&self) {
		let mut IDs = Vec::new();

		let _ = self.ActiveTreeViews.scan::<String, ()>(.., |ID, _| {
			IDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for ID in IDs {
			self.ActiveTreeViews.remove(&ID);
		}

		dev_log!("extensions", "[TreeViewState] All tree views cleared");
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Surface::TreeViewStateDTO::Struct as TreeViewStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Surface::TreeViews::Struct;
