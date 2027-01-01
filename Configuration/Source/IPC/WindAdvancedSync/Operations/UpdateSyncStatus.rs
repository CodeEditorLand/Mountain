//! # LibraryMountain::IPC::WindAdvancedSync::Operations::UpdateSyncStatus: recompute sync counters
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync)`: locks `document_sync`, recomputes
//!   `sync_status.total_documents`, `synced_documents`, `conflicted_documents`
//!   and `offline_documents` from `synchronized_documents`, and stamps
//!   `last_sync_time` with the current Unix time in seconds.
//! - `MUST` recover a poisoned `document_sync` lock by taking the inner guard
//!   (mechanism: `Locked` shape).
//!
//! ## Limits
//!
//! - Does not update `sync_status.last_sync_duration_ms` or touch
//!   `pending_changes`.
//! - Does not report lock or clock failures; a clock before the Unix epoch
//!   stamps 0.

/// Recomputes the aggregate sync counters and stamps `last_sync_time`.
#[cfg(not(feature = "ReactorWindSync"))]
pub(crate) async fn Fn(Sync:&WindAdvancedSync) {

	let mut sync = M!(Locked(Sync.document_sync));

	sync.sync_status.total_documents = sync.synchronized_documents.len() as u32;

	sync.sync_status.synced_documents = sync
		.synchronized_documents
		.values()
		.filter(|doc| matches!(doc.sync_state, SyncState::Synced))
		.count() as u32;

	sync.sync_status.conflicted_documents = sync
		.synchronized_documents
		.values()
		.filter(|doc| matches!(doc.sync_state, SyncState::Conflicted))
		.count() as u32;

	sync.sync_status.offline_documents = sync
		.synchronized_documents
		.values()
		.filter(|doc| matches!(doc.sync_state, SyncState::Offline))
		.count() as u32;

	sync.last_sync_time = Hosted::Time::Now_Seconds::Fn();
}

/// Reactor mode: sends the typed `UpdateSyncStatus` command to the
/// document-sync reactor and awaits the reply sent after the new snapshot is
/// published.
#[cfg(feature = "ReactorWindSync")]
pub(crate) async fn Fn(Sync:&WindAdvancedSync) {

	Sync.document_sync.UpdateSyncStatus().await;
}

use std::time::SystemTime;

use crate::IPC::WindAdvancedSync::{
	Document::SyncState::DocumentSyncState as SyncState,
	UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
};
