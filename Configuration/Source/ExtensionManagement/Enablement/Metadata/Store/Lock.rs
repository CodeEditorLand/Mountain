//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Lock: Lock

/// Serialises load-modify-save cycles in this process.
pub(in crate::ExtensionManagement::Enablement::Metadata) static Const:OnceLock<
	Mutex<()>,

> = OnceLock::new();

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};
