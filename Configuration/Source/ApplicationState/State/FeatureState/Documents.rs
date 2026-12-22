//! # LibraryMountain::ApplicationState::State::FeatureState::Documents: open document state
//!
//! ## Contract
//!
//! - `DocumentState`: holds `DocumentStateDTO` values keyed by URI.
//! - `GetAll`/`Get`/`AddOrUpdate`/`Remove`/`Clear`/`Count`/`Contains`/
//!   `GetURIs`: read, mutate and query the open document map.
//!
//! ## Limits
//!
//! - A missing URI yields `None`; removing an absent URI is a no-op.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	dev_log,
};

/// Open documents state containing documents by URI.
#[derive(Clone)]
pub struct DocumentState {

	/// Open documents organized by URI.
	pub OpenDocuments:Arc<BBTreeMap<String, DocumentStateDTO>>,
}

impl Default for DocumentState {

	fn default() -> Self {
		dev_log!(
			"model",

			"[DocumentState] Initializing default document state..."
		);

		Self { OpenDocuments:Arc::new(BBTreeMap::new()) }
	}
}

impl DocumentState {

	/// Gets all open documents.
	pub fn GetAll(&self) -> HashMap<String, DocumentStateDTO> {
		self.OpenDocuments.range_cloned::<String, _>(..).collect()
	}

	/// Gets a document by its URI.
	pub fn Get(&self, uri:&str) -> Option<DocumentStateDTO> {
		self.OpenDocuments.read(uri, |_, Document| Document.clone())
	}

	/// Adds or updates a document.
	pub fn AddOrUpdate(&self, uri:String, document:DocumentStateDTO) {
		let _ = self.OpenDocuments.insert(uri, document);

		dev_log!("model", "[DocumentState] Document added/updated");
	}

	/// Removes a document by its URI.
	pub fn Remove(&self, uri:&str) {
		self.OpenDocuments.remove(uri);

		dev_log!("model", "[DocumentState] Document removed: {}", uri);
	}

	/// Clears all open documents.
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

	/// Gets the count of open documents.
	pub fn Count(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.OpenDocuments.scan::<String, ()>(.., |_, _| {
			Count += 1;

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Checks if a document exists.
	pub fn Contains(&self, uri:&str) -> bool {
		self.OpenDocuments.contains_key(uri)
	}

	/// Gets all document URIs.
	pub fn GetURIs(&self) -> Vec<String> {
		self.OpenDocuments
			.range_cloned::<String, _>(..)
			.map(|(URI, _)| URI)
			.collect()
	}
}
