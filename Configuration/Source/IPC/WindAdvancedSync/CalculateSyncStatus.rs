//! # Mountain::IPC::WindAdvancedSync::CalculateSyncStatus: count documents
//! per sync state
//!
//! ## Contract
//!
//! - `Fn(documents:&HashMap<String, SynchronizedDocument>) -> SyncStatus`: sets
//!   `total_documents` to the map length and counts the `Synced`, `Conflicted`
//!   and `Offline` entries.
//! - `MUST` leave `last_sync_duration_ms` at `0` (mechanism: the field is
//!   written as a literal).
//!
//! ## Limits
//!
//! - Does not count `Modified` documents in a separate field, so `synced +
//!   conflicted + offline` can be less than `total_documents`.
//! - Does not measure a sync duration.

use std::collections::HashMap;

use crate::IPC::WindAdvancedSync::{
	SyncState,
	SyncStatus,
	SynchronizedDocument,
};

/// Derives a `SyncStatus` snapshot from `documents`.
pub(crate) fn Fn(
	documents:&HashMap<String, SynchronizedDocument>,
) -> SyncStatus {
	let total = documents.len() as u32;

	let synced = documents
		.values()
		.filter(|d| d.sync_state == SyncState::Synced)
		.count() as u32;

	let conflicted = documents
		.values()
		.filter(|d| d.sync_state == SyncState::Conflicted)
		.count() as u32;

	let offline = documents
		.values()
		.filter(|d| d.sync_state == SyncState::Offline)
		.count() as u32;

	SyncStatus {
		conflicted_documents:conflicted,

		last_sync_duration_ms:0,

		offline_documents:offline,

		synced_documents:synced,

		total_documents:total,
	}
}
