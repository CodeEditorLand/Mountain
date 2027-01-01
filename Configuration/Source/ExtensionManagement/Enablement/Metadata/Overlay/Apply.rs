//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Apply: Apply

/// Overlays the persisted metadata fields onto a scanned description.
pub fn Fn(Description:&mut ExtensionDescriptionStateDTO) {

	Apply_With::Fn(Description, &All::Fn());
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::{
		Overlay::Apply_With,
		Record::All,
	},
	dev_log,
};
