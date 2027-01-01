//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Contains: Contains

impl EditorDocuments {
	/// Checks if a document exists.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Contains(&self, uri: &str) -> bool {
		self.OpenDocuments.contains_key(uri)
	}

	/// Checks if a document exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn Contains(&self, uri: &str) -> bool {
		self.OpenDocuments.contains_key(uri)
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
