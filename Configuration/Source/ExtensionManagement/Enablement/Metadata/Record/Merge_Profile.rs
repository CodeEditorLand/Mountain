//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Merge_Profile: Merge_Profile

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
use crate::ExtensionManagement::Enablement::Metadata::Store::Profile_Key;
use crate::ExtensionManagement::Enablement::Metadata::Store::Save;

/// Merges `Fields` into the base entry for `ID` and, when `ProfileLocation` is
/// supplied, into the profile-scoped entry for that location as well.
///
/// The base entry remains the scan default; the scoped entry lets
/// `Overlay::Apply_With_Profile::Fn` return that profile's flags without changing the base.
pub fn Fn(
	ID:&str,

	Fields:&Map<String, Value>,

	ProfileLocation:Option<&str>,
) -> Value {
	let _Guard = Guard::Fn().lock();

	let mut Entries = Load::Fn();

	let Key = ID.to_lowercase();

	let Merged = Merge_Fields::Fn(&mut Entries, &Key, Fields);

	if let Some(Location) = ProfileLocation.filter(|Each| !Each.is_empty()) {
		let Scoped = Profile_Key::Fn(&Key, Location);

		let _ = Merge_Fields::Fn(&mut Entries, &Scoped, Fields);
	}

	Save::Fn(&Entries);

	Merged
}
