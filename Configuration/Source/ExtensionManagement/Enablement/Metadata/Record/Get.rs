//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Get: Get

/// The stored metadata object for one extension id, if any.
pub fn Fn(ID:&str) -> Option<Value> {
	let _Guard = Guard::Fn().lock();

	Load::Fn().get(&ID.to_lowercase()).cloned()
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
