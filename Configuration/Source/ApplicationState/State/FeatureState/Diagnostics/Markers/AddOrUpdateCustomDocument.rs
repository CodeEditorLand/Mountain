//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::AddOrUpdateCustomDocument: AddOrUpdateCustomDocument

#[cfg(not(feature = "ReactorDiagnostics"))]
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

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Adds or updates a custom document.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `AddOrUpdateCustomDocument` command's reply after the new snapshot is
	/// published.
	pub async fn AddOrUpdateCustomDocument(
		&self,

		id:String,

		document:CustomDocumentStateDTO,
	) {
		self.Handle.AddOrUpdateCustomDocument(id, document).await;

		dev_log!("extensions", "[MarkerState] Custom document added/updated");
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	};


use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::DocumentCustomDocumentStateDTO as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::DiagnosticsMarkers as MarkerState,
	},
	dev_log,
};
