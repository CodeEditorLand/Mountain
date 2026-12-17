//! # Mountain::ApplicationState::Internal::Persistence::MementoLoader::AttemptMementoRecovery
//!
//! ## What this is
//!
//! Side-channel: writes the corrupted memento payload to a `.json.backup`
//! sibling so a human can inspect the original; the load path stays
//! best-effort.
//!
//! ## What it refuses
//!
//! - Backup write failures: logged as errors, never propagated.

use std::{fs, path::Path};

use crate::dev_log;

/// Public entry point for this module.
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
