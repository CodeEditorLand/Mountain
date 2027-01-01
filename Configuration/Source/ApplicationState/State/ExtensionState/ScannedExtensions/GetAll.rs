//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::GetAll: GetAll

impl ExtensionStateScannedExtensionsRow {

	/// Gets all scanned extensions.
	pub fn GetAll(&self) -> BBTreeMap<String, ExtensionDescriptionStateDTO> {
		self.ScannedExtensions.range_cloned::<String, _>(..).collect()
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow,
	},
	dev_log,
};
