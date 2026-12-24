//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Remove: Remove

impl Struct {
	/// Removes a document by its URI.
	pub fn Remove(&self, uri:&str) {
		self.OpenDocuments.remove(uri);

		dev_log!("model", "[DocumentState] Document removed: {}", uri);
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct as DocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Editor::Documents::Struct;
