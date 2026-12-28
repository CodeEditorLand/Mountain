//! # LibraryMountain::Environment::Transport::StorageProvider::Debouncer::FlushPendingWrites: checkpoint storage now

/// Writes the supplied global and workspace storage maps to disk immediately,
/// bypassing the debounce window. Called by `storage:optimize` so extensions
/// and VS Code storage services can force a checkpoint before a hot-reload or
/// workspace close.
///
/// First flushes every queued snapshot through the shared persistence owner,
/// then saves each supplied non-empty map. A path that is `None` or a map that
/// is empty is skipped. Direct saves advance the store generation, so an older
/// queued snapshot that fires later cannot overwrite this checkpoint.
pub async fn Fn(
	GlobalPath:Option<std::path::PathBuf>,

	WorkSpacePath:Option<std::path::PathBuf>,

	GlobalData:HashMap<String, Value>,

	WorkSpaceData:HashMap<String, Value>,
) {

	FlushAllPendingWrites::Fn().await;

	match GlobalPath {
		Some(Path) => {
			if !GlobalData.is_empty() {
				if let Err(Error) = MementoStore::Save(&Path, &GlobalData) {
					dev_log!(
						"storage",

						"error: [StorageProvider] Failed to checkpoint global \
						 storage '{}': {}",
						Path.display(),

						Error
					);
				}
			}
		},

		None => {},
	}

	match WorkSpacePath {
		Some(Path) => {
			if !WorkSpaceData.is_empty() {
				if let Err(Error) = MementoStore::Save(&Path, &WorkSpaceData) {
					dev_log!(
						"storage",

						"error: [StorageProvider] Failed to checkpoint \
						 workspace storage '{}': {}",
						Path.display(),

						Error
					);
				}
			}
		},

		None => {},
	}
}

use std::collections::HashMap;

use serde_json::Value;

use super::FlushAllPendingWrites::Fn as FlushAllPendingWrites;

use crate::{ApplicationState::Internal::Persistence::MementoStore, dev_log};
