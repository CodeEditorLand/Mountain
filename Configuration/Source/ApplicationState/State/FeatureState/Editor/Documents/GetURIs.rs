//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetURIs: GetURIs

impl EditorDocuments {

	/// Gets all document URIs.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn GetURIs(&self) -> Vec<String> {
		self.OpenDocuments
			.range_cloned::<String, _>(..)
			.map(|(URI, _)| URI)
			.collect()
	}

	/// Gets all document URIs in key order from the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn GetURIs(&self) -> Vec<String> {
		self.OpenDocuments
			.Snapshot()
			.range_cloned::<String, _>(..)
			.map(|(URI, _)| URI)
			.collect()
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
