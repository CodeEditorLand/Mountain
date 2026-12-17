//! # Mountain::IPC::WindAdvancedSync::UpdateSyncStatus
//!
//! ## What this is
//!
//! Recomputes the aggregate `sync_status` counters (total/synced/conflicted/
//! offline documents) from the tracked document map and stamps
//! `last_sync_time`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure recomputation over locked state.

use std::time::SystemTime;

use crate::IPC::WindAdvancedSync::{SyncState, WindAdvancedSync};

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

	sync.last_sync_time = M!(Since(SystemTime::now()));
}
