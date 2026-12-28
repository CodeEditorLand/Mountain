//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Clear: Clear

impl Struct {

	/// Clears all open documents.
	#[cfg(not(feature = "ReactorDocuments"))]
	pub fn Clear(&self) {
		let mut URIs = Vec::new();

		let _ = self.OpenDocuments.scan::<String, ()>(.., |URI, _| {
			URIs.push(URI.clone());

			std::ops::ControlFlow::Continue(())
		});

		for URI in URIs {
			self.OpenDocuments.remove(&URI);
		}

		dev_log!("model", "[DocumentState] All documents cleared");
	}

	/// Clears all open documents through the typed document reactor.
	#[cfg(feature = "ReactorDocuments")]
	pub async fn Clear(&self) {
		self.OpenDocuments.clear().await;

		dev_log!("model", "[DocumentState] All documents cleared");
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
