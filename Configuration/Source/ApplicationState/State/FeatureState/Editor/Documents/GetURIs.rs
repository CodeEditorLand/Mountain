//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetURIs: GetURIs

impl Struct {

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
		let Snapshot = self.OpenDocuments.Snapshot();

		Snapshot.range_cloned::<String, _>(..).map(|(URI, _)| URI).collect()
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO,
		State::FeatureState::Editor::Documents::Struct,
	},
	dev_log,
};
