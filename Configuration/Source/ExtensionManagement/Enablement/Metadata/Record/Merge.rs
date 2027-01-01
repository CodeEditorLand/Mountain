//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Merge: Merge
//!
//! Merges `Fields` into the persisted object for `ID` in one atomic
//! load-modify-write transaction on the shared `Hosted::Persistence::Store`
//! (`extension-metadata` schema). The store's per-path gate serializes
//! concurrent metadata writers, so no module-local lock is held.

/// Merges `Fields` into the persisted object for `ID` and returns the merged
/// object.
pub fn Fn(ID:&str, Fields:&Map<String, Value>) -> Value {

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

			return Merge_Fields::Fn(&mut Entries, &Key, Fields);
		},
	};

	let mut Merged_Value:Option<Value> = None;

	let Outcome = Store.Modify(|Entries| {
		let mut Map_Entries:Map<String, Value> =
			std::mem::take(&mut *Entries).into_iter().collect();

		let Merged = Merge_Fields::Fn(&mut Map_Entries, &Key, Fields);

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
	},
	dev_log,
};
