//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With: Apply_With

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With_Profile;

/// Overlays the persisted metadata fields onto a scanned description from a
/// map already loaded with `All`.
pub fn Fn(
	Description:&mut ExtensionDescriptionStateDTO,

	Persisted:&Map<String, Value>,
) {
	Apply_With_Profile::Fn(Description, Persisted, None);
}
