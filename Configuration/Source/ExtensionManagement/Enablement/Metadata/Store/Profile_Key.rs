//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Profile_Key: Profile_Key

/// The profile-scoped key for one id and serialized profile location.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn(
	ID:&str,

	ProfileLocation:&str,
) -> String {

	format!("{}@{}", ID.to_lowercase(), ProfileLocation)
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
