//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::All: All

/// The whole persisted metadata map, keyed by lowercased extension id.
pub fn Fn() -> Map<String, Value> { Load::Fn() }

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::Load,
	dev_log,
};
