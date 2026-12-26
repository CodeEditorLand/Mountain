//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Get: Get

impl Struct {

	/// Gets a document by its URI.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Get(&self, uri:&str) -> Option<DocumentStateDTO> {
		self.OpenDocuments.read(uri, |_, Document| Document.clone())
	}

	/// Gets a document by its URI from the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn Get(&self, uri:&str) -> Option<DocumentStateDTO> {
		self.OpenDocuments.read(uri, |_, Document| Document.clone())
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
