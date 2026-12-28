//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetCustomDocuments: GetCustomDocuments

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> HashMap<String, CustomDocumentStateDTO> {
		self.ActiveCustomDocuments.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> HashMap<String, CustomDocumentStateDTO> {
		self.Handle.Read(|Snapshot| {
			Snapshot
				.ActiveCustomDocuments
				.iter()
				.map(|(ID, Document)| (ID.clone(), (**Document).clone()))
				.collect()
		})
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
