//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Contains: Contains

impl Struct {
	/// Checks if a document exists.
	pub fn Contains(&self, uri:&str) -> bool {
		self.OpenDocuments.contains_key(uri)
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Documents::Struct;
