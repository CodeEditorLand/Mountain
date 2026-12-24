//! # LibraryMountain::ProcessManagement::InitializationData::Identity::GetOrGenerateMachineID: machine id load/generate
//!
//! ## Contract
//!
//! - `Fn(<AppDataDir>) -> String`: loads the persistent machine ID from
//!   `machine-id.txt` in `app_data_dir`, generating and saving a new UUID when
//!   the file is missing or empty.
//! - Read, directory-creation and write failures are logged; the generated ID
//!   is returned and cached even when it could not be persisted.
//!
//! ## Limits
//!
//! - Does not guarantee the generated machine ID was persisted.

use std::path::PathBuf;

use uuid::Uuid;

use crate::dev_log;

/// Loads the persistent machine ID from `machine-id.txt` in `app_data_dir`,
/// generating and saving a new UUID when the file is missing or empty.
///
/// Read, directory-creation and write failures are logged; the generated ID is
/// returned and cached even when it could not be persisted.
pub(in super::super) async fn Fn(app_data_dir:&PathBuf) -> String {
	// Process-lifetime cache: the second caller per boot skips the disk
	// read entirely.
	match super::MachineCache::Const.get() {
		Some(Cached) => {
			return Cached.clone();
		},

		None => {},
	}

	let machine_id_path = app_data_dir.join("machine-id.txt");

	// Try to load existing machine ID using async I/O so the Tokio
	// worker thread is not parked during the disk read at boot.
	match tokio::fs::read_to_string(&machine_id_path).await {
		Ok(content) => {
			let trimmed = content.trim();

			if !trimmed.is_empty() {
				dev_log!(
					"cocoon",
					"[InitializationData] Loaded existing machine ID from disk"
				);

				return super::MachineCache::Const
					.get_or_init(|| trimmed.to_string())
					.clone();
			}
		},

		Err(_) => {},
	}

	// Generate and save new machine ID
	let new_machine_id = Uuid::new_v4().to_string();

	// Ensure directory exists
	match machine_id_path.parent() {
		Some(parent) => {
			match tokio::fs::create_dir_all(parent).await {
				Err(e) => {
					dev_log!(
						"cocoon",
						"warn: [InitializationData] Failed to create machine \
						 ID directory: {}",
						e
					);
				},

				Ok(_) => {},
			}
		},

		None => {},
	}

	// Save to disk
	match tokio::fs::write(&machine_id_path, &new_machine_id).await {
		Err(e) => {
			dev_log!(
				"cocoon",
				"warn: [InitializationData] Failed to persist machine ID to \
				 disk: {}",
				e
			);
		},

		Ok(_) => {
			dev_log!(
				"cocoon",
				"[InitializationData] Generated and persisted new machine ID"
			);
		},
	}

	super::MachineCache::Const.get_or_init(|| new_machine_id).clone()
}
