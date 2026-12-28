//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDocuments"))]
impl Default for Struct {

	fn default() -> Self {
		dev_log!(
			"model",

			"[DocumentState] Initializing default document state..."
		);

		Self { OpenDocuments:Arc::new(BBTreeMap::new()) }
	}
}

/// `ReactorDocuments` mode: the handle starts with an empty-map snapshot. No
/// task is spawned here, so `default()` stays valid outside a Tokio runtime;
/// the actor starts lazily on the first async write.
#[cfg(feature = "ReactorDocuments")]
impl Default for Struct {

	fn default() -> Self {
		dev_log!(
			"model",

			"[DocumentState] Initializing default document state..."
		);

		Self { OpenDocuments:super::Reactor::Handle::Handle::new() }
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
