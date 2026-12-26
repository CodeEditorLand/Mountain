//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Path: Path

/// The persisted metadata file path.
pub fn Fn() -> PathBuf {

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("extensions.metadata.json")
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};
