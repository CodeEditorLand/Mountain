//! # LibraryMountain::ApplicationState::Internal::Persistence::MementoLoader::AttemptMementoRecovery: backup corrupted memento payloads
//!
//! ## Contract
//!
//! - `Fn(<FilePath>, <CorruptedContent>) -> ()`: writes `<CorruptedContent>` to
//!   `<FilePath>` with its extension replaced by `json.backup`.
//! - `MUST` log success at warn level and failure at error level under the
//!   `storage` tag.
//! - Refuses nothing: write failures are logged and discarded (mechanism: unit
//!   return type).
//!
//! ## Limits
//!
//! - Does not create parent directories or report the backup path to the
//!   caller.
//! - Overwrites an existing `.json.backup` sibling.

use std::{fs, path::Path};

use crate::dev_log;

/// Writes `<CorruptedContent>` to the `.json.backup` sibling of `<FilePath>`.
///
/// Logs the outcome under `storage`; a write failure is not returned.
pub fn Fn(FilePath:&Path, CorruptedContent:&str) {

	let BackupPath = FilePath.with_extension("json.backup");

	match fs::write(&BackupPath, CorruptedContent) {
		Ok(()) => {
			dev_log!(
				"storage",

				"warn: [MementoLoader] Created backup of corrupted memento \
				 at: {}",
				BackupPath.display()
			)
		},

		Err(E) => {
			dev_log!(
				"storage",

				"error: [MementoLoader] Failed to create backup of corrupted \
				 memento at '{}': {}",
				BackupPath.display(),

				E
			)
		},
	}
}
