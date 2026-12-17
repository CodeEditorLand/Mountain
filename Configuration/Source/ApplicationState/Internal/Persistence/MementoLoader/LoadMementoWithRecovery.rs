//! # Mountain::ApplicationState::Internal::Persistence::MementoLoader::LoadMementoWithRecovery
//!
//! ## What this is
//!
//! Result-typed memento loader: returns `Ok(empty)` for missing files,
//! `Err(FileSystemIO)` for read failures and `Err(SerializationError)` for
//! parse failures (with a timestamped corruption backup written as a side
//! effect), used during recovery flows where the caller must know loading
//! failed.
//!
//! ## What it refuses
//!
//! - Read and parse failures: explicit errors carrying the path and
//!   description.

use std::{collections::HashMap, fs, path::Path};

use CommonLibrary::Error::Common;
use serde_json::Value;

use crate::{
	ApplicationState::Internal::Persistence::MementoLoader::CreateCorruptedBackup,
	dev_log,
};

/// Public entry point for this module.
pub fn Fn(
	StorageFilePath:&Path,
) -> Result<HashMap<String, Value>, Common::Enum> {
	if !StorageFilePath.exists() {
		dev_log!(
			"storage",
			"[MementoLoader] Memento file does not exist: {}",
			StorageFilePath.display()
		);

		return Ok(HashMap::new());
	}

	let Content = fs::read_to_string(StorageFilePath).map_err(|E| {
		Common::Enum::FileSystemIO {
			Path:StorageFilePath.to_path_buf(),
			Description:format!("Failed to read memento file: {}", E),
		}
	})?;

	serde_json::from_str(&Content).map_err(|E| {
		CreateCorruptedBackup::Fn(StorageFilePath, &Content);

		Common::Enum::SerializationError {
			Description:format!(
				"Failed to parse memento JSON from '{}': {}",
				StorageFilePath.display(),
				E
			),
		}
	})
}
