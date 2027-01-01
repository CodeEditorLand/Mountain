//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Merge_Profile: Merge_Profile
//!
//! Merges `Fields` into the base entry for `ID` and, when `ProfileLocation` is
//! supplied, into the profile-scoped entry for that location as well.
//!
//! The base entry remains the scan default; the scoped entry lets
//! `Overlay::Apply_With_Profile::Fn` return that profile's flags without
//! changing the base. Both writes happen in one atomic load-modify-write
//! transaction on the shared `Hosted::Persistence::Store` (`extension-metadata`
//! schema), serialized by the store's per-path gate.
pub fn Fn(
	ID:&str,

	Fields:&Map<String, Value>,

	ProfileLocation:Option<&str>,
) -> Value {

	let Key = ID.to_lowercase();

	let Store = match Open::Fn() {
		Ok(Store) => Store,

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: [ExtensionMetadata] failed to open {}: {}",

				Path::Fn().display(),

				Error
			);

			let mut Entries = Map::new();

			let Merged = Merge_Fields::Fn(&mut Entries, &Key, Fields);

			if let Some(Location) =
				ProfileLocation.filter(|Each| !Each.is_empty())

			{
				let Scoped = Profile_Key::Fn(&Key, Location);

				let _ = Merge_Fields::Fn(&mut Entries, &Scoped, Fields);
			}

			return Merged;
		},
	};

	let mut Merged_Value:Option<Value> = None;

	let Outcome = Store.Modify(|Entries| {
		let mut Map_Entries:Map<String, Value> =
			std::mem::take(&mut *Entries).into_iter().collect();

		let Merged = Merge_Fields::Fn(&mut Map_Entries, &Key, Fields);

		if let Some(Location) = ProfileLocation.filter(|Each| !Each.is_empty())

		{
			let Scoped = Profile_Key::Fn(&Key, Location);

			let _ = Merge_Fields::Fn(&mut Map_Entries, &Scoped, Fields);
		}

		*Entries = Map_Entries.into_iter().collect();

		Merged_Value = Some(Merged.clone());

		(Merged, true)
	});

	match Outcome {
		Ok(Modified) => Modified.Value,

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: [ExtensionMetadata] failed to write {}: {}",

				Path::Fn().display(),

				Error
			);

			Merged_Value.unwrap_or_else(|| {
				let mut Entries = Map::new();

				Merge_Fields::Fn(&mut Entries, &Key, Fields)
			})
		},
	}
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::{
		Merge_Fields,
		Open,
		Path,
		Profile_Key,
	},
	dev_log,
};
