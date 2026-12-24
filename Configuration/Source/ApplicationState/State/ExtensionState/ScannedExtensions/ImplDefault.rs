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

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;
