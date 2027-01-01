//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Clear: Clear

impl EditorDocuments {

	/// Clears all open documents.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Clear(&self) {
		let mut URIs = Vec::new();

		let _ = self.OpenDocuments.scan::<String, ()>(.., |URI, _| {
			URIs.push(URI.clone());

			std::ops::ControlFlow::Continue(())
		});

		for URI in URIs {
			self.OpenDocuments.remove(&URI);
		}

		dev_log!("model", "[DocumentState] All documents cleared");
	}

	/// Clears all open documents through the typed document reactor.
	#[cfg(feature = "ReactorDocuments")]
	pub async fn Clear(&self) {
		self.OpenDocuments.clear().await;

		dev_log!("model", "[DocumentState] All documents cleared");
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
