//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::GetAll: GetAll

impl Struct {
	/// Gets all scanned extensions.
	pub fn GetAll(&self) -> BBTreeMap<String, ExtensionDescriptionStateDTO> {
		self.ScannedExtensions.range_cloned::<String, _>(..).collect()
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::Struct,
	},
	dev_log,
};
