//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Contains: Contains

impl Struct {
	/// Checks if a document exists.
	pub fn Contains(&self, uri:&str) -> bool {
		self.OpenDocuments.contains_key(uri)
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
