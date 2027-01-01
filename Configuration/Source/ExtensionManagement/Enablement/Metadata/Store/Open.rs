//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Open: Open
//!
//! Opens the shared `Hosted::Persistence::Store` for the extension-metadata
//! record (`extension-metadata` schema). The store owns the per-path write
//! gate, so record operations run their load-modify-write transactions through
//! `Store::Modify` without a module-local lock.

/// Opens the shared metadata store for the metadata record path.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn()

-> Result<Hosted::Persistence::Store::Store, Hosted::Persistence::Error::Error>
{

	Hosted::Persistence::Store::Store::Open(
		Path::Fn(),

		Hosted::Persistence::Options::Options::New(Path::Schema),
	)
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::Path,
	dev_log,
};
