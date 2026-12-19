//! # Mountain::IPC::WindAdvancedSync::ApplyDocumentChange: apply one queued
//! document change
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync, change:DocumentChange) -> Result<(), String>`:
//!   asks `CheckForConflicts` about `change`, marks the matching entry in
//!   `pending_changes[change.document_id]` as `applied` when its `change_id` is
//!   found, and logs the elapsed time.
//! - `MUST` refuse a change that `CheckForConflicts` rejects (mechanism:
//!   `Result`).
//! - Refuses a conflict with `"Conflict detected: <cause>"` (mechanism:
//!   `Result` via `match` on `CheckForConflicts`).
//!
//! ## Limits
//!
//! - Does not modify document content: the `Update`, `Insert` and `Delete` arms
//!   are empty and `Move`/`Other` are only logged as unsupported.
//! - Returns `Ok(())` when `pending_changes` has no entry for the document or
//!   the change id, so a change can be reported applied without being marked.
//! - Recovers a poisoned `document_sync` lock by taking the inner guard
//!   (`Locked`).

use crate::{
	IPC::WindAdvancedSync::{ChangeType, DocumentChange, WindAdvancedSync},
	dev_log,
};

/// Checks `change` for conflicts, marks it applied and logs its duration.
///
/// # Errors
/// Returns `"Conflict detected: <cause>"` when `CheckForConflicts` rejects the
/// change.
pub(crate) async fn Fn(
	Sync:&WindAdvancedSync,

	change:DocumentChange,
) -> Result<(), String> {
	dev_log!("lifecycle", "Applying document change: {}", change.change_id);

	let change_start = std::time::Instant::now();

	// Check for conflicts before applying changes
	match Sync.CheckForConflicts(&change).await {
		Err(conflict) => {
			dev_log!("lifecycle", "Conflict detected: {}", conflict);

			return Err(format!("Conflict detected: {}", conflict));
		},

		Ok(_) => {},
	}

	// No content is applied yet: these arms are placeholders.
	match change.change_type {
		ChangeType::Update => {},

		ChangeType::Insert => {},

		ChangeType::Delete => {},

		_ => {
			dev_log!(
				"lifecycle",
				"Unsupported change type: {:?}",
				change.change_type
			);
		},
	}

	// Mark change as applied
	let mut sync = M!(Locked(Sync.document_sync));

	match sync.pending_changes.get_mut(&change.document_id) {
		Some(changes) => {
			match changes.iter().position(|c| c.change_id == change.change_id) {
				Some(change_idx) => {
					changes[change_idx].applied = true;
				},

				None => {},
			}
		},

		None => {},
	}

	// Time the change for the log line below.
	let change_duration = change_start.elapsed();

	dev_log!(
		"ipc",
		"[WindAdvancedSync] Change applied successfully in {:.2}ms: {}",
		change_duration.as_millis(),
		change.change_id
	);

	Ok(())
}
