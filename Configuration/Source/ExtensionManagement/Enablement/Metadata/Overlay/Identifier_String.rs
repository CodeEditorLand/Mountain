//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Identifier_String: Identifier_String

/// The canonical identifier string of one description.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn(
	Description:&ExtensionDescriptionStateDTO,
) -> String {

	Description
		.Identifier
		.get("value")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| {
			if Description.Publisher.is_empty() {
				Description.Name.clone()
			} else {
				format!("{}.{}", Description.Publisher, Description.Name)
			}
		})
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	dev_log,
};
