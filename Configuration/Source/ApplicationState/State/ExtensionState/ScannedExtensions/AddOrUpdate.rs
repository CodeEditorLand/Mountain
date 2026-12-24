//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::AddOrUpdate: AddOrUpdate

use std::collections::HashMap;
use std::sync::Arc;
use bbtree::BBTreeMap;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;
use crate::dev_log;
use crate::ApplicationState::State::ExtensionState::ScannedExtensions::Struct;

impl Struct {
	/// Adds or updates an extension.
	pub fn AddOrUpdate(
		&self,

		identifier:String,

		Extension:ExtensionDescriptionStateDTO,
	) {
		let _ = self.ScannedExtensions.insert(identifier, Extension);

		dev_log!("extensions", "[ScannedExtensions] Extension added/updated");
	}
}
