//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::RemoveStatusBarItem: RemoveStatusBarItem

impl MarkerState {
	/// Removes a status bar item by its ID.
	pub fn RemoveStatusBarItem(&self, id:&str) {
		self.ActiveStatusBarItems.remove(id);

		dev_log!("extensions", "[MarkerState] Status bar item removed: {}", id);
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
	},
	dev_log,
};
