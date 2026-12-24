//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Load: Load

/// Reads the metadata map; a missing or malformed file is empty.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn() -> Map<String, Value> {
	match fs::read_to_string(Path::Fn()) {
		Ok(Text) => {
			match serde_json::from_str::<Value>(&Text) {
				Ok(Value::Object(Entries)) => Entries,

				_ => Map::new(),
			}
		},

		Err(_) => Map::new(),
	}
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Store::Path;
