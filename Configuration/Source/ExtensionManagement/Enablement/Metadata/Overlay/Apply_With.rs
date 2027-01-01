//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With: Apply_With

/// Overlays the persisted metadata fields onto a scanned description from a
/// map already loaded with `All`.
pub fn Fn(
	Description: &mut ExtensionDescriptionStateDTO,

	Persisted: &Map<String, Value>,
) {
	Apply_With_Profile::Fn(Description, Persisted, None);
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Overlay::Apply_With_Profile,
	dev_log,
};
