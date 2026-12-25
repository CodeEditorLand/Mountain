//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::AddOrUpdate: AddOrUpdate

impl Struct {
	/// Adds or updates a document.
	pub fn AddOrUpdate(&self, uri:String, document:DocumentStateDTO) {
		let _ = self.OpenDocuments.insert(uri, document);

		dev_log!("model", "[DocumentState] Document added/updated");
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
