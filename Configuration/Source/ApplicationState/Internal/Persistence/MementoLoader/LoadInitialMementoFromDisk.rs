//! # Mountain::ApplicationState::Internal::Persistence::MementoLoader::LoadInitialMementoFromDisk
//!
//! ## What this is
//!
//! Best-effort synchronous memento loader for `ApplicationState::default()`:
//! missing file returns an empty map, parse failures write a `.backup` via
//! `AttemptMementoRecovery`, read failures create the parent directory and
//! initialisation always succeeds.
//!
//! ## What it refuses
//!
//! - Nothing at this level: failures are logged and yield an empty map.

use std::{collections::HashMap, fs, path::Path};

use serde_json::Value;

use crate::{
	ApplicationState::Internal::Persistence::MementoLoader::AttemptMementoRecovery,
	dev_log,
};

/// Public entry point for this module.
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
