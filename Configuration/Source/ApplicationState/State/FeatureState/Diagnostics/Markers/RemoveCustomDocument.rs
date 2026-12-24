//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::RemoveCustomDocument: RemoveCustomDocument

impl MarkerState {
	/// Removes a custom document by its ID.
	pub fn RemoveCustomDocument(&self, id:&str) {
		self.ActiveCustomDocuments.remove(id);

		dev_log!("extensions", "[MarkerState] Custom document removed: {}", id);
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct as MarkerState;
