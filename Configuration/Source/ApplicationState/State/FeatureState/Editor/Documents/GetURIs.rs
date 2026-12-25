//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetURIs: GetURIs

impl Struct {
	/// Gets all document URIs.
	pub fn GetURIs(&self) -> Vec<String> {
		self.OpenDocuments
			.range_cloned::<String, _>(..)
			.map(|(URI, _)| URI)
			.collect()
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
