//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Path: Path

/// Persistence schema identifier for the extension-metadata record.
pub(crate) const Schema:&str = "extension-metadata";

/// The persisted metadata file path.
///
/// The file is a typed versioned record owned by `Hosted::Persistence`
/// (schema `extension-metadata`); legacy bare-map files migrate on read.
pub fn Fn() -> PathBuf {

	crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
		.join("extensions.metadata.json")
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
