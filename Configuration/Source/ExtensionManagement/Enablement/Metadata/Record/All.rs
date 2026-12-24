//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::All: All

/// The whole persisted metadata map, keyed by lowercased extension id.
pub fn Fn() -> Map<String, Value> {
	let _Guard = Guard::Fn().lock();

	Load::Fn()
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Store::Guard;
use crate::ExtensionManagement::Enablement::Metadata::Store::Load;
