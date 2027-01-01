//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Get: Get

/// The stored metadata object for one extension id, if any.
pub fn Fn(ID:&str) -> Option<Value> {

	Load::Fn().get(&ID.to_lowercase()).cloned()
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::Load,
	dev_log,
};
