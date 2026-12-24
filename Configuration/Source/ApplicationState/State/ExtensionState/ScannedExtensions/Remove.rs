//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Remove: Remove

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;

impl Struct {
	/// Removes an extension by its identifier.
	pub fn Remove(&self, identifier:&str) {
		self.ScannedExtensions.remove(identifier);

		dev_log!(
			"extensions",
			"[ScannedExtensions] Extension removed: {}",
			identifier
		);
	}
}
