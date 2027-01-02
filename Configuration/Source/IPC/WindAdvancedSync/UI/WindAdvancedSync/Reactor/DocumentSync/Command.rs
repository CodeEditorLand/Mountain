//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Command: Command

/// Typed commands accepted by the document-sync reactor.
pub enum Command {
	/// Inserts or replaces a tracked document as `Synced`, version 1, with an
	/// empty content hash and the current timestamp.
	AddDocument {
		/// Stable document identifier and map key.
		document_id: String,

		/// Path of the synchronized file.
		file_path: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Records that a change was applied: optionally updates the tracked
	/// document's content hash, version, timestamp and sync state, then marks
	/// the matching pending change applied.
	RecordAppliedChange {
		/// Document the change applies to.
		document_id: String,

		/// Identifier of the applied change.
		change_id: String,

		/// New content hash when content was materialised for a tracked
		/// document; `None` leaves document metadata untouched.
		content_hash: Option<String>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Recomputes the aggregate counters and stamps `last_sync_time` in
	/// seconds; `last_sync_duration_ms` is left untouched.
	UpdateSyncStatus {
		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Counts `Modified` documents; when any exist, stamps `last_sync_time`
	/// in milliseconds and recomputes `sync_status` (resetting
	/// `last_sync_duration_ms` to 0).
	SyncTick {
		/// Completes with the serialized status and modified count, or `None`
		/// when no document is `Modified`.
		reply: oneshot::Sender<Option<(Value, usize)>>,
	},
}

use serde_json::Value;
use tokio::sync::oneshot;
