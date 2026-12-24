//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetAll: GetAll

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Documents::Struct;

impl Struct {
	/// Gets all open documents.
	pub fn GetAll(&self) -> HashMap<String, DocumentStateDTO> {
		self.OpenDocuments.range_cloned::<String, _>(..).collect()
	}
}
