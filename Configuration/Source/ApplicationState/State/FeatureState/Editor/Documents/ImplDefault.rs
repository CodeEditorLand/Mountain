//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"model",
			"[DocumentState] Initializing default document state..."
		);

		Self { OpenDocuments:Arc::new(BBTreeMap::new()) }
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
