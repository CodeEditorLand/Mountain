//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetURIs: GetURIs

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Documents::Struct;

impl Struct {
	/// Gets all document URIs.
	pub fn GetURIs(&self) -> Vec<String> {
		self.OpenDocuments
			.range_cloned::<String, _>(..)
			.map(|(URI, _)| URI)
			.collect()
	}
}
