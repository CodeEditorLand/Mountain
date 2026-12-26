//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::GetAll: GetAll

impl Struct {

	/// Gets all open documents.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn GetAll(&self) -> HashMap<String, DocumentStateDTO> {
		self.OpenDocuments.range_cloned::<String, _>(..).collect()
	}

	/// Gets all open documents from the latest immutable snapshot.
	#[cfg(feature = "ReactorDocuments")]
	pub fn GetAll(&self) -> HashMap<String, DocumentStateDTO> {
		let Snapshot = self.OpenDocuments.Snapshot();

		Snapshot.range_cloned::<String, _>(..).collect()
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
