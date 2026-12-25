//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetCustomDocuments: GetCustomDocuments

impl MarkerState {
	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> HashMap<String, CustomDocumentStateDTO> {
		self.ActiveCustomDocuments.range_cloned::<String, _>(..).collect()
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
