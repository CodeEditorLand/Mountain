//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoLoader::LoadInitialMementoFromDisk: best-effort memento load
//!
//! ## Contract
//!
//! - `Fn(<StorageFilePath>) -> HashMap<String, Value>`: reads and parses the
//!   JSON file; returns an empty map when the file is missing, unreadable or
//!   unparseable.
//! - `MUST` write a `.json.backup` via `AttemptMementoRecovery::Fn` on a parse
//!   failure and create the parent directory on a read failure.
//! - Refuses nothing: every failure is logged and yields an empty map
//!   (mechanism: infallible return type).
//!
//! ## Limits
//!
//! - Does not retry the read after creating the missing parent directory.
//! - Error details exist only in the `storage` log.

use std::{collections::HashMap, fs, path::Path};

use serde_json::Value;

use crate::{
	ApplicationState::Internal::Persistence::MementoLoader::AttemptMementoRecovery,
	dev_log,
};

/// Loads the memento JSON map from `<StorageFilePath>`, returning an empty map
/// on any failure.
pub fn Fn(StorageFilePath:&Path) -> HashMap<String, Value> {

	if !StorageFilePath.exists() {
		dev_log!(
			"storage",

			"[MementoLoader] Memento file does not exist: {}",

			StorageFilePath.display()
		);

		return HashMap::new();
	}

	match fs::read_to_string(StorageFilePath) {
		Ok(Content) => {
			serde_json::from_str(&Content).unwrap_or_else(|Error| {
				dev_log!(
					"storage",

					"error: [MementoLoader] Failed to parse JSON from '{}': \
					 {}. Attempting recovery.",
					StorageFilePath.display(),

					Error
				);

				AttemptMementoRecovery::Fn(StorageFilePath, &Content);

				HashMap::new()
			})
		},

		Err(Error) => {
			dev_log!(
				"storage",

				"error: [MementoLoader] Failed to read '{}': {}. Attempting \
				 recovery.",
				StorageFilePath.display(),

				Error
			);

			match StorageFilePath.parent() {
				Some(Parent) => {
					if !Parent.exists()

						&& let Err(DirError) = fs::create_dir_all(Parent)

					{
						dev_log!(
							"storage",

							"warn: [MementoLoader] Failed to create directory \
							 '{}': {}",
							Parent.display(),

							DirError
						);
					}
				},

				_ => {},
			}

			HashMap::new()
		},
	}
}
