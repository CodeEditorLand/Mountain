//! CONFLICT DETECTION: Microsoft-inspired conflict resolution. Rejects a
//! change when the target document was modified within the last 10 seconds
//! or is already in conflicted state.

use std::time::SystemTime;

use FactoryMacro::T;

use crate::IPC::WindAdvancedSync::{
	DocumentChange,
	SyncState,
	WindAdvancedSync,
};

pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	change:&DocumentChange,
) -> Result<(), String> {
	let sync = T!(Locked(Sync.document_sync));

	// Check if document exists and has been modified since last sync
	match sync.synchronized_documents.get(&change.document_id) {
		Some(document) => {
			let current_time = T!(Since(SystemTime::now()));

			// If document was modified recently (within last 10 seconds),
			// potential conflict
			if current_time - document.last_modified < 10 {
				return Err(format!(
					"Document {} was modified recently ({}s ago)",
					document.document_id,
					current_time - document.last_modified
				));
			}

			// Check sync state for conflicts
			if matches!(document.sync_state, SyncState::Conflicted) {
				return Err(format!(
					"Document {} is in conflicted state",
					document.document_id
				));
			}
		},

		None => {},
	}

	Ok(())
}
