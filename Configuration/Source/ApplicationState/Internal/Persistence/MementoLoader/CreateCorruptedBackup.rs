//! # Mountain::ApplicationState::Internal::Persistence::MementoLoader::CreateCorruptedBackup
//!
//! ## What this is
//!
//! Writes failed-to-parse content to a `.json.corrupted.YYYYMMDD_HHMMSS`
//! sibling so repeated recovery attempts do not clobber each other.
//!
//! ## What it refuses
//!
//! - Write failures: logged as errors, never propagated to the caller.

use std::{fs, path::Path};

use crate::dev_log;

/// Public entry point for this module.
pub fn Fn(FilePath:&Path, Content:&str) {
	let Timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");

	let BackupPath =
		FilePath.with_extension(format!("json.corrupted.{}", Timestamp));

	match fs::write(&BackupPath, Content) {
		Ok(()) => {
			dev_log!(
				"storage",
				"[MementoLoader] Created corrupted backup at: {}",
				BackupPath.display()
			)
		},

		Err(E) => {
			dev_log!(
				"storage",
				"error: [MementoLoader] Failed to create corrupted backup at \
				 '{}': {}",
				BackupPath.display(),
				E
			)
		},
	}
}
