//! # LibraryMountain::ApplicationState::State::ExtensionState::ScannedExtensions::AddOrUpdate: AddOrUpdate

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::ExtensionState::ScannedExtensions::Struct,
	},
	dev_log,
};
