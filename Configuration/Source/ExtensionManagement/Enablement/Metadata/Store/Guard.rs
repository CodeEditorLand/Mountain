//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Guard: Guard

/// The in-process metadata file lock.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn() -> &'static Mutex<()> { Lock::Const.get_or_init(|| Mutex::new(())) }

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Store::Lock;
