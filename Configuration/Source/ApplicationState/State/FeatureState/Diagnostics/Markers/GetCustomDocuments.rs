//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::GetCustomDocuments: GetCustomDocuments

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> BBTreeMap<String, CustomDocumentStateDTO> {
		self.ActiveCustomDocuments.range_cloned::<String, _>(..).collect()
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Gets all active custom documents.
	pub fn GetCustomDocuments(
		&self,
	) -> BBTreeMap<String, CustomDocumentStateDTO> {
		self.Handle.Read(|Snapshot| {
			Snapshot
				.ActiveCustomDocuments
				.iter()
				.map(|(ID, Document)| (ID.clone(), (**Document).clone()))
				.collect()
		})
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	};

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::DiagnosticsMarkers as MarkerState,
	},
	dev_log,
};
