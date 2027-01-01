//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetAll: GetAll

impl EditorDocuments {

	/// Gets all open documents.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn GetAll(&self) -> BBTreeMap<String, DocumentStateDTO> {
		self.OpenDocuments.range_cloned::<String, _>(..).collect()
	}

	/// Gets all open documents from the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn GetAll(&self) -> BBTreeMap<String, DocumentStateDTO> {
		self.OpenDocuments.Snapshot().range_cloned::<String, _>(..).collect()
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO,
		State::FeatureState::Editor::Documents::EditorDocuments,
	},
	dev_log,
};
