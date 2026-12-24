//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Remove: Remove

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Store::Guard;
use crate::ExtensionManagement::Enablement::Metadata::Store::Load;
use crate::ExtensionManagement::Enablement::Metadata::Store::Save;

/// Removes the persisted metadata for one extension id.
pub fn Fn(ID:&str) {
	let _Guard = Guard::Fn().lock();

	let mut Entries = Load::Fn();

	let Base = ID.to_lowercase();

	let Prefix = format!("{}@", Base);

	let Removed = Entries.remove(&Base).is_some();

	// A profile-scoped entry lives beside the base entry under
	// `<id>@<profile location>`; uninstalling drops every scope for the id.
	let Scoped:Vec<String> = Entries
		.keys()
		.filter(|Key| Key.starts_with(&Prefix))
		.cloned()
		.collect();

	for Key in &Scoped {
		Entries.remove(Key);
	}

	if Removed || !Scoped.is_empty() {
		Save::Fn(&Entries);
	}
}
