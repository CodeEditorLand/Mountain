//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::AddOrUpdate: AddOrUpdate

impl EditorDocuments {
	/// Adds or updates a document.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn AddOrUpdate(&self, uri: String, document: DocumentStateDTO) {
		let _ = self.OpenDocuments.insert(uri, document);

		dev_log!("model", "[DocumentState] Document added/updated");
	}

	/// Adds or updates a document through the typed document reactor.
	#[cfg(feature = "ReactorDocuments")]
	pub async fn AddOrUpdate(&self, uri: String, document: DocumentStateDTO) {
		self.OpenDocuments.insert(uri, document).await;

		dev_log!("model", "[DocumentState] Document added/updated");
	}
}

use std::sync::Arc;

use crate::{
	ApplicationState::{
		DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
		State::FeatureState::Editor::Documents::EditorDocuments,
	},
	dev_log,
};
