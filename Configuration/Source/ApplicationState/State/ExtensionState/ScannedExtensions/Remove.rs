//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Remove: Remove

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::Struct,
	},
	dev_log,
};
