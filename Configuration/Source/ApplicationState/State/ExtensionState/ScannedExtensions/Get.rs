//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Get: Get

impl ExtensionStateScannedExtensionsRow {
	/// Gets an extension by its identifier.
	pub fn Get(
		&self,

		identifier: &str,
	) -> Option<ExtensionDescriptionStateDTO> {
		self.ScannedExtensions
			.read(identifier, |_, Extension| Extension.clone())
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
