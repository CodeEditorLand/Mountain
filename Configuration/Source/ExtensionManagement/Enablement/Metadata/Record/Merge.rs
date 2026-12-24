//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Merge: Merge

/// Merges `Fields` into the persisted object for `ID` and returns the merged
/// object.
pub fn Fn(ID:&str, Fields:&Map<String, Value>) -> Value {
	let _Guard = Guard::Fn().lock();

	let mut Entries = Load::Fn();

	let Key = ID.to_lowercase();

	let Merged = Merge_Fields::Fn(&mut Entries, &Key, Fields);

	Save::Fn(&Entries);

	Merged
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Store::Guard;
use crate::ExtensionManagement::Enablement::Metadata::Store::Load;
use crate::ExtensionManagement::Enablement::Metadata::Store::Merge_Fields;
use crate::ExtensionManagement::Enablement::Metadata::Store::Save;
