//! # Mountain::IPC::WindAdvancedSync::CheckForConflicts
//!
//! ## What this is
//!
//! Conflict detection: rejects a change when the target document was modified
//! within the last 10 seconds or is already in `SyncState::Conflicted`.
//!
//! ## What it refuses
//!
//! - Recent modifications and conflicted documents: error strings naming the
//!   document; unknown documents pass.

use std::time::SystemTime;

use crate::IPC::WindAdvancedSync::{
	DocumentChange,
	SyncState,
	WindAdvancedSync,
};

pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	change:&DocumentChange,
) -> Result<(), String> {
	let sync = M!(Locked(Sync.document_sync));

	// Check if document exists and has been modified since last sync
	match sync.synchronized_documents.get(&change.document_id) {
		Some(document) => {
			let current_time = M!(Since(SystemTime::now()));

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
