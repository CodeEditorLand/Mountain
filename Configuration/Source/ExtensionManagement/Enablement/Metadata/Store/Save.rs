//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Store::Save: Save

/// Writes the metadata map through a sibling temporary file.
pub(in crate::ExtensionManagement::Enablement::Metadata) fn Fn(Entries:&Map<String, Value>) {
	let Target = Path::Fn();

	if let Some(Parent) = Target.parent() {
		let _ = fs::create_dir_all(Parent);
	}

	let Text = serde_json::to_string_pretty(&Value::Object(Entries.clone()))
		.unwrap_or_else(|_| "{}".to_string());

	let Temp = Target.with_extension("json.tmp");

	if fs::write(&Temp, &Text).is_err() {
		let _ = fs::write(&Target, &Text);

		return;
	}

	if fs::rename(&Temp, &Target).is_err() {
		// Windows refuses to rename onto an existing file; replace the target
		// once and fall back to a direct write if the retry fails too.
		let _ = fs::remove_file(&Target);

		if fs::rename(&Temp, &Target).is_err() {
			let _ = fs::remove_file(&Temp);

			if let Err(Error) = fs::write(&Target, &Text) {
				dev_log!(
					"extensions",
					"warn: [ExtensionMetadata] failed to write {}: {}",
					Target.display(),
					Error
				);
			}
		}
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
