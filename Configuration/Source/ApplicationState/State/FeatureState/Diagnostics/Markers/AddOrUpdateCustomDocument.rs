//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::AddOrUpdateCustomDocument: AddOrUpdateCustomDocument

impl MarkerState {
	/// Adds or updates a custom document.
	pub fn AddOrUpdateCustomDocument(
		&self,

		id:String,

		document:CustomDocumentStateDTO,
	) {
		let _ = self.ActiveCustomDocuments.insert(id, document);

		dev_log!("extensions", "[MarkerState] Custom document added/updated");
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
