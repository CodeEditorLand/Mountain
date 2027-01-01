//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Load: Load
//!
//! Loads the persisted extension-metadata map through the shared
//! `Hosted::Persistence::Store` owner (`extension-metadata` schema). A missing
//! or malformed file is empty; a legacy bare JSON object map migrates on read
//! and a malformed file is backed up by the owner before this binding returns
//! an empty map.

/// Reads the metadata map; a missing or malformed file is empty.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn()

-> Map<String, Value> {

	let Store = match Hosted::Persistence::Store::Store::Open(
		Path::Fn(),

		Hosted::Persistence::Options::Options::New(Path::Schema),
	) {
		Ok(Store) => Store,

		Err(_) => {
			return Map::new();
		},
	};

	match Store.Load() {
		Ok(Loaded) => Loaded.Record.Entries.into_iter().collect(),

		Err(_) => Map::new(),
	}
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::Path,
	dev_log,
};
