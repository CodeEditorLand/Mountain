//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::Contains: Contains

impl Struct {

	/// Checks if an extension exists.
	pub fn Contains(&self, identifier:&str) -> bool {
		self.ScannedExtensions.contains_key(identifier)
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
