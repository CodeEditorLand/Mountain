//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!(
			"extensions",
			"[ScannedExtensions] Initializing default scanned extensions..."
		);

		Self { ScannedExtensions:Arc::new(BBTreeMap::new()) }
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::Struct,
	},
	dev_log,
};
