//! # Mountain::ApplicationState::Internal::Persistence::MementoLoader::CreateCorruptedBackup: timestamped corrupted memento backup
//!
//! ## Contract
//!
//! - `Fn(<FilePath>, <Content>) -> ()`: writes `<Content>` to `<FilePath>` with
//!   its extension replaced by `json.corrupted.<YYYYMMDD_HHMMSS>` using UTC.
//! - `MUST` log success and failure under the `storage` tag.
//! - Refuses nothing: write failures are logged and discarded (mechanism: unit
//!   return type).
//!
//! ## Limits
//!
//! - Timestamp resolution is one second; two failures in the same second
//!   overwrite the same backup file.
//! - Does not create parent directories or return the backup path.

use std::{fs, path::Path};

use crate::dev_log;

/// Writes `<Content>` to a timestamped `json.corrupted.<YYYYMMDD_HHMMSS>`
/// sibling of `<FilePath>`.
///
/// Logs the outcome under `storage`; a write failure is not returned.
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
