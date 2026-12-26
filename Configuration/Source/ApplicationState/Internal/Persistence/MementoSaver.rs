//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoSaver: atomic memento save
//!
//! ## Contract
//!
//! - `Fn(<StorageFilePath>, <MementoData>) -> Result<(), Error_Common::Enum>`:
//!   creates the parent directory when missing, pretty-prints `<MementoData>`
//!   as JSON, writes `<StorageFilePath>` with extension `json.tmp`, then
//!   renames it over the target.
//! - Under `ReactorMementos` the caller passes the snapshot map read
//!   synchronously from the scope handle (`GetGlobalMemento` /
//!   `GetWorkSpaceMemento`); the signature and persisted format are unchanged.
//! - `MUST` remove the temporary file when the rename fails.
//! - Refuses directory, serialization, write and rename failures as
//!   `FileSystemIO` or `SerializationError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not fsync the temporary file or directory.
//! - Error descriptions are for logs, not a stable machine-readable contract.

/// Saves `<MementoData>` to `<StorageFilePath>` as pretty JSON through a
/// temporary file and rename.
///
/// # Errors
///
/// Returns `Error_Common::Enum::FileSystemIO` when the parent directory cannot
/// be created, the temporary file cannot be written, or the rename fails;
/// returns `Error_Common::Enum::SerializationError` when the map cannot be
/// serialized.
pub async fn Fn(
	StorageFilePath:&Path,

	MementoData:&HashMap<String, Value>,
) -> Result<(), Error_Common::Enum> {

	match StorageFilePath.parent() {
		Some(parent) => {
			if !parent.exists() {
				fs::create_dir_all(parent).map_err(|e| {
					dev_log!(
						"storage",

						"error: [MementoSaver] Failed to create directory \
						 '{}': {}",
						parent.display(),

						e
					);

					Error_Common::Enum::FileSystemIO {
						Description:format!(
							"Failed to create directory: {}",

							e
						),
						Path:parent.to_path_buf(),
					}
				})?;

				dev_log!(
					"storage",

					"[MementoSaver] Created directory: {}",

					parent.display()
				);
			}
		},

		None => {},
	}

	let json_content =
		serde_json::to_string_pretty(MementoData).map_err(|e| {
			dev_log!(
				"storage",

				"error: [MementoSaver] Failed to serialize memento data: {}",

				e
			);

			Error_Common::Enum::SerializationError {
				Description:format!("Failed to serialize memento data: {}", e),
			}
		})?;

	let temp_path = StorageFilePath.with_extension("json.tmp");

	fs::write(&temp_path, json_content).map_err(|e| {
		dev_log!(
			"storage",

			"error: [MementoSaver] Failed to write memento to temp file '{}': \
			 {}",
			temp_path.display(),

			e
		);

		Error_Common::Enum::FileSystemIO {
			Description:format!("Failed to write memento: {}", e),
			Path:temp_path.clone(),
		}
	})?;

	fs::rename(&temp_path, StorageFilePath).map_err(|e| {
		dev_log!(
			"storage",

			"error: [MementoSaver] Failed to rename temp file to '{}': {}",

			StorageFilePath.display(),

			e
		);

		let _ = fs::remove_file(&temp_path);

		Error_Common::Enum::FileSystemIO {
			Description:format!("Failed to rename memento file: {}", e),
			Path:StorageFilePath.to_path_buf(),
		}
	})?;

	dev_log!(
		"storage",

		"[MementoSaver] Successfully saved memento to: {}",

		StorageFilePath.display()
	);

	Ok(())
}

use std::{collections::HashMap, fs, path::Path};

use serde_json::Value;

use Common::Error::Common as Error_Common;

use crate::dev_log;
