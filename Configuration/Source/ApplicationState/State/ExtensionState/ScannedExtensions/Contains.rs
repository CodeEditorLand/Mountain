//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Contains: Contains

impl ExtensionStateScannedExtensionsRow {

	/// Checks if an extension exists.
	pub fn Contains(&self, identifier:&str) -> bool {
		self.ScannedExtensions.contains_key(identifier)
	}
}

use std::sync::Arc;


use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
	},
	dev_log,
};
