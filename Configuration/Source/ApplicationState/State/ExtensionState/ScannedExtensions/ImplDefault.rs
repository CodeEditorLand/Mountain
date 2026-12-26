//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorExtensionState"))]
impl Default for Struct {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ScannedExtensions] Initializing default scanned extensions..."
		);

		Self { ScannedExtensions:Arc::new(BBTreeMap::new()) }
	}
}

/// `ReactorExtensionState` mode: the handle starts with an empty snapshot and
/// spawns nothing, so `default()` stays valid outside a Tokio runtime; the
/// actor starts lazily on the first async write.
#[cfg(feature = "ReactorExtensionState")]
impl Default for Struct {

	fn default() -> Self {
		dev_log!(
			"extensions",

			"[ScannedExtensions] Initializing default scanned extensions..."
		);

		Self { ScannedExtensions:super::Reactor::Handle::Handle::new() }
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
