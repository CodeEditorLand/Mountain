//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::RemoveCustomDocument: RemoveCustomDocument

#[cfg(not(feature = "ReactorDiagnostics"))]
impl MarkerState {

	/// Removes a custom document by its ID.
	pub fn RemoveCustomDocument(&self, id:&str) {
		self.ActiveCustomDocuments.remove(id);

		dev_log!("extensions", "[MarkerState] Custom document removed: {}", id);
	}
}

#[cfg(feature = "ReactorDiagnostics")]
impl MarkerState {

	/// Removes a custom document by its ID.
	///
	/// # Reactor mode
	///
	/// Under `ReactorDiagnostics` this is an `async fn`: it awaits the typed
	/// `RemoveCustomDocument` command's reply after the new snapshot is
	/// published.
	pub async fn RemoveCustomDocument(&self, id:&str) {
		self.Handle.RemoveCustomDocument(id).await;

		dev_log!("extensions", "[MarkerState] Custom document removed: {}", id);
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU32, Ordering as AtomicOrdering},
	},
};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO,
		State::FeatureState::Diagnostics::Markers::Struct as MarkerState,
	},
	dev_log,
};
