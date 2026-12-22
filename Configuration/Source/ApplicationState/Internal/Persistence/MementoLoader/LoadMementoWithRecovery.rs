//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoLoader::LoadMementoWithRecovery: fallible memento load
//!
//! ## Contract
//!
//! - `Fn(<StorageFilePath>) -> Result<HashMap<String, Value>,
//!   Error_Common::Enum>`: missing file yields `Ok` with an empty map.
//! - Refuses a read failure as `FileSystemIO` and a parse failure as
//!   `SerializationError`, each carrying the path and description (mechanism:
//!   `Result`).
//! - `MUST` write a timestamped corruption backup via
//!   `CreateCorruptedBackup::Fn` before returning a parse error.
//!
//! ## Limits
//!
//! - Does not create missing parent directories or retry.
//! - Writes a corruption backup only for parse failures, not read failures.

use std::{collections::HashMap, fs, path::Path};

use Common::Error::Common as Error_Common;

use serde_json::Value;

use crate::{
	ApplicationState::Internal::Persistence::MementoLoader::CreateCorruptedBackup,
	dev_log,
};

/// Loads the memento JSON map from `<StorageFilePath>`, returning an error on
/// read or parse failure.
pub fn Fn(
	StorageFilePath:&Path,
) -> Result<HashMap<String, Value>, Error_Common::Enum> {

	if !StorageFilePath.exists() {
		dev_log!(
			"storage",

			"[MementoLoader] Memento file does not exist: {}",

			StorageFilePath.display()
		);

		return Ok(HashMap::new());
	}

	let Content = fs::read_to_string(StorageFilePath).map_err(|E| {
		Error_Common::Enum::FileSystemIO {
			Description:format!("Failed to read memento file: {}", E),
			Path:StorageFilePath.to_path_buf(),
		}
	})?;

	serde_json::from_str(&Content).map_err(|E| {
		CreateCorruptedBackup::Fn(StorageFilePath, &Content);

		Error_Common::Enum::SerializationError {
			Description:format!(
				"Failed to parse memento JSON from '{}': {}",

				StorageFilePath.display(),

				E
			),
		}
	})
}
