//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::AddOrUpdateCustomDocument: AddOrUpdateCustomDocument

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use Common::SourceControlManagement::DTO::Group;
use Common::SourceControlManagement::DTO::Provider;
use Common::SourceControlManagement::DTO::Resource;
use Common::StatusBar::DTO::Struct;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::Struct;

impl Struct {
	/// Adds or updates a custom document.
	pub fn AddOrUpdateCustomDocument(
		&self,

		id:String,

		document:CustomDocumentStateDTO,
	) {
		let _ = self.ActiveCustomDocuments.insert(id, document);

		dev_log!("extensions", "[MarkerState] Custom document added/updated");
	}
}
