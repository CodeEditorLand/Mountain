//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Record::Remove: Remove
//!
//! Removes the base entry and every profile-scoped entry for one extension id
//! in one atomic load-modify-write transaction on the shared
//! `Hosted::Persistence::Store` (`extension-metadata` schema). The mutation
//! reports no change when the id was absent, so no write occurs then.

/// Removes the persisted metadata for one extension id.
pub fn Fn(ID:&str) {

	let Store = match Open::Fn() {
		Ok(Store) => Store,

		Err(Error) => {
			dev_log!(
				"extensions",

				"warn: [ExtensionMetadata] failed to open {}: {}",

				Path::Fn().display(),

				Error
			);

			return;
		},
	};

	if let Err(Error) = Store.Modify(|Entries| {
		let mut Map_Entries:Map<String, Value> =
			std::mem::take(&mut *Entries).into_iter().collect();

		let Base = ID.to_lowercase();

		let Prefix = format!("{}@", Base);

		let Removed = Map_Entries.remove(&Base).is_some();

		// A profile-scoped entry lives beside the base entry under
		// `<id>@<profile location>`; uninstalling drops every scope for the id.
		let Scoped:Vec<String> = Map_Entries
			.keys()
			.filter(|Key| Key.starts_with(&Prefix))
			.cloned()
			.collect();

		for Key in &Scoped {
			Map_Entries.remove(Key);
		}

		*Entries = Map_Entries.into_iter().collect();

		((), Removed || !Scoped.is_empty())
	}) {
		dev_log!(
			"extensions",

			"warn: [ExtensionMetadata] failed to write {}: {}",

			Path::Fn().display(),

			Error
		);
	}
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;

use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::{Open, Path},
	dev_log,
};
