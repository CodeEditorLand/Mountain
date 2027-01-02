//! # LibraryMountain::IPC::WindAdvancedSync::Operations::StartSyncTask::SyncOnce: one synchronization tick: count modified documents, stamp `last_sync_time`, recompute `sync_status` and emit the update event

/// One synchronization tick: count every modified document, stamp
/// `last_sync_time`, recompute `sync_status`, and emit
/// `mountain_sync_status_update` after releasing the lock.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn` passes the Tauri
/// handle's `emit` behind the environment gate, the tests pass a listener that
/// re-enters the state.
///
/// Returns the number of modified documents when `Emit` accepts the event,
/// otherwise 0; a poisoned lock or an empty modified set also returns 0.
#[cfg(not(feature = "ReactorWindSync"))]
pub(in crate::IPC::WindAdvancedSync::Operations::Tasks::StartSyncTask) fn Fn<
	F,
>(
	DocumentSync: &Arc<Mutex<DocumentSynchronization>>,

	Emit: F,
) -> usize
where
	F: Fn(&str, Value) -> bool, {
	match {
		let Eliminated: Option<(Value, usize)> = {
			let Ok(mut Sync) = DocumentSync.lock() else {
				return 0;
			};

			let ModifiedDocuments: Vec<String> = Sync
				.synchronized_documents
				.iter()
				.filter(|(_, Document)| {
					Document.sync_state == SyncState::Modified
				})
				.map(|(DocumentID, _)| DocumentID.clone())
				.collect();

			if ModifiedDocuments.is_empty() {
				None
			} else {
				dev_log!(
					"ipc",
					"Synchronizing {} documents",
					ModifiedDocuments.len()
				);

				// Simulate synchronization process
				Sync.last_sync_time = Hosted::Time::Now_Millis::Fn();

				// Update sync status
				Sync.sync_status = WindAdvancedSync::CalculateSyncStatus(
					&Sync.synchronized_documents,
				);

				Some((
					serde_json::to_value(&Sync.sync_status)
						.unwrap_or(Value::Null),
					ModifiedDocuments.len(),
				))
			}
		};

		Eliminated
	} {
		Some((Payload, Count)) => {
			if Emit("mountain_sync_status_update", Payload) { Count } else { 0 }
		},

		None => 0,
	}
}

/// Reactor mode: awaits the typed `SyncTick` reply from the document-sync
/// reactor (which already published the new snapshot), then calls `Emit`
/// outside the actor. Returns the modified count when `Emit` accepts the
/// event, otherwise 0; an empty modified set also returns 0.
#[cfg(feature = "ReactorWindSync")]
pub(in crate::IPC::WindAdvancedSync) async fn Fn<F>(
	DocumentSync: &DocumentSyncHandle,

	Emit: F,
) -> usize
where
	F: Fn(&str, Value) -> bool, {
	match DocumentSync.SyncTick().await {
		Some((Payload, Count)) => {
			if Emit("mountain_sync_status_update", Payload) { Count } else { 0 }
		},

		None => 0,
	}
}

#[cfg(feature = "ReactorWindSync")]
use crate::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::DocumentSync::Handle::Handle as DocumentSyncHandle;

use std::{
	sync::{Arc, Mutex},
};

use serde_json::Value;

use crate::{
	IPC::WindAdvancedSync::{
		Document::{
			DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
			SyncState::DocumentSyncState as SyncState,
		},
		UI::WindAdvancedSync::UIWindAdvancedSync as WindAdvancedSync,
	},
	dev_log,
};
