//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Apply: Apply

/// Overlays the persisted metadata fields onto a scanned description.
pub fn Fn(Description:&mut ExtensionDescriptionStateDTO) {
	let Persisted = All::Fn();

	Apply_With::Fn(Description, &Persisted);
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With;
use crate::ExtensionManagement::Enablement::Metadata::Record::All;
