//! # LibraryMountain::IPC::WindAdvancedSync::Operations::CheckForConflicts: reject conflicting
//! changes
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync, change:&DocumentChange) -> Result<(),
//!   String>`: looks up `change.document_id` in `synchronized_documents` and
//!   rejects the change when the document was modified less than 10 seconds ago
//!   or its state is `Conflicted`.
//! - Refuses a recent modification with `"Document <id> was modified recently
//!   (<n>s ago)"` and a conflicted document with `"Document <id> is in
//!   conflicted state"` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Passes an unknown document id without a conflict check (mechanism: the
//!   `None` arm of the map lookup).
//! - Does not guard a `last_modified` later than the clock: the `u64`
//!   subtraction can underflow (panic in debug, wrap in release).
//! - Checks the recent-modification rule before the conflicted state, so a
//!   recent conflicted document reports the recent-modification error.
//! - Recovers a poisoned `document_sync` lock by taking the inner guard.

/// Rejects `change` when its document was modified within 10 seconds or is
/// conflicted.
///
/// # Errors
/// Returns the recent-modification or conflicted-state message naming the
/// document.
#[cfg(not(feature = "ReactorWindSync"))]
pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	change:&DocumentChange,
) -> Result<(), String> {

	// Check if document exists and has been modified since last sync
	match M!(Locked(Sync.document_sync))
		.synchronized_documents
		.get(&change.document_id)

	{
		Some(document) => {
			let current_time = Hosted::Time::Now_Seconds::Fn();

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

/// Reactor mode: reads the latest immutable document-sync snapshot through the
/// reactor handle; no mutex is taken.
#[cfg(feature = "ReactorWindSync")]
pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	change:&DocumentChange,
) -> Result<(), String> {

	Sync.document_sync.CheckForConflicts(change)
}

use std::time::SystemTime;

use crate::IPC::WindAdvancedSync::{
	Document::{
		DocumentChange::DocumentDocumentChange as DocumentChange,
		SyncState::DocumentSyncState as SyncState,
	},
	UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
};
