//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Contains: Contains

impl Struct {

	/// Checks if a document exists.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Contains(&self, uri:&str) -> bool {
		self.OpenDocuments.contains_key(uri)
	}

	/// Checks if a document exists in the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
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
