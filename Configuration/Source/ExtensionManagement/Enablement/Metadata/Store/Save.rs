//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Save: Save

/// Writes the metadata map through a sibling temporary file; a failure is
/// logged and never replaces the persisted metadata with an empty object.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn(
	Entries:&Map<String, Value>,
) {
	let Target = Path::Fn();

	let Text =
		match serde_json::to_string_pretty(&Value::Object(Entries.clone())) {
			Ok(Text) => Text,

			Err(Error) => {
				dev_log!(
					"extensions",
					"warn: [ExtensionMetadata] failed to serialize {}: {}",
					Target.display(),
					Error
				);

				return;
			},
		};

	if let Err(Error) = Hosted::File::WriteAtomic::Fn(&Target, &Text) {
		dev_log!(
			"extensions",
			"warn: [ExtensionMetadata] failed to write {}: {}",
			Target.display(),
			Error
		);
	}
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::Store::Path,
	dev_log,
};
