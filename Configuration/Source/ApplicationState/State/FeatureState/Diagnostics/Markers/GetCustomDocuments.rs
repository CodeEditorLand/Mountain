//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetCustomDocuments: GetCustomDocuments

impl MarkerState {
	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> HashMap<String, CustomDocumentStateDTO> {
		self.ActiveCustomDocuments.range_cloned::<String, _>(..).collect()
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
