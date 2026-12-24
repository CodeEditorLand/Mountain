//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Get: Get

impl Struct {
	/// Gets an extension by its identifier.
	pub fn Get(&self, identifier:&str) -> Option<ExtensionDescriptionStateDTO> {
		self.ScannedExtensions
			.read(identifier, |_, Extension| Extension.clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;
