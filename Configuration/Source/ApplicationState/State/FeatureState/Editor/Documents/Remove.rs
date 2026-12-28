//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Remove: Remove

impl Struct {

	/// Removes a document by its URI.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Remove(&self, uri:&str) {
		self.OpenDocuments.remove(uri);

		dev_log!("model", "[DocumentState] Document removed: {}", uri);
	}

	/// Removes a document by its URI through the typed document reactor.
	#[cfg(feature = "ReactorDocuments")]
	pub async fn Remove(&self, uri:&str) {
		let _ = self.OpenDocuments.remove(uri).await;

		dev_log!("model", "[DocumentState] Document removed: {}", uri);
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
