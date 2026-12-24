//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::GetAll: GetAll

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;

impl Struct {
	/// Gets all scanned extensions.
	pub fn GetAll(&self) -> HashMap<String, ExtensionDescriptionStateDTO> {
		self.ScannedExtensions.range_cloned::<String, _>(..).collect()
	}
}
