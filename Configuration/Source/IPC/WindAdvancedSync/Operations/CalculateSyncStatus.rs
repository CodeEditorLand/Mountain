//! # LibraryMountain::IPC::WindAdvancedSync::Operations::CalculateSyncStatus: count documents
//! per sync state
//!
//! ## Contract
//!
//! - `Fn(documents:&BBTreeMap<String, SynchronizedDocument>) -> SyncStatus`:
//!   sets `total_documents` to the map length and counts the `Synced`,
//!   `Conflicted` and `Offline` entries.
//! - `MUST` leave `last_sync_duration_ms` at `0` (mechanism: the field is
//!   written as a literal).
//!
//! ## Limits
//!
//! - Does not count `Modified` documents in a separate field, so `synced +
//!   conflicted + offline` can be less than `total_documents`.
//! - Does not measure a sync duration.

/// Derives a `SyncStatus` snapshot from `documents`.
pub(crate) fn Fn(
	documents: &BBTreeMap<String, SynchronizedDocument>,
) -> SyncStatus {
	let total = documents.len() as u32;

	let synced = documents
		.values()
		.filter(|d| d.sync_state == SyncState::Synced)
		.count() as u32;

	SyncStatus {
		conflicted_documents: documents
			.values()
			.filter(|d| d.sync_state == SyncState::Conflicted)
			.count() as u32,

		last_sync_duration_ms: 0,

		offline_documents: documents
			.values()
			.filter(|d| d.sync_state == SyncState::Offline)
			.count() as u32,

		synced_documents: synced,

		total_documents: total,
	}
}

use bbtree::unsync::BBTreeMap;

use crate::IPC::WindAdvancedSync::Document::{
	SyncState::DocumentSyncState as SyncState,
	SyncStatus::DocumentSyncStatus as SyncStatus,
	SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
};
