//! # LibraryMountain::IPC::WindAdvancedSync::Operations::StartSyncTask: periodic sync-status tick
//!
//! ## Contract
//!
//! - `Fn(Sync:&WindAdvancedSync)`: spawns a 5 s Tokio interval that calls
//!   `SyncOnce` on each tick with an emit sink gated by
//!   `LAND_SYNC_STATUS_EMIT`.
//! - `SyncOnce::Fn(DocumentSync:&Arc<Mutex<DocumentSynchronization>>, Emit:F)
//!   -> usize`: counts documents in `SyncState::Modified`, stamps
//!   `last_sync_time` in milliseconds, recomputes `sync_status`, and emits
//!   `mountain_sync_status_update` with the serialized status after the guard
//!   is dropped; returns the modified count when `Emit` accepts the event,
//!   otherwise 0.
//! - `MUST` release the `document_sync` guard before calling `Emit`.
//! - Refuses a poisoned lock, an empty modified set, or a rejected emit by
//!   returning 0 (mechanism: `match` / `let ... else` / boolean test).
//!
//! ## Limits
//!
//! - Does not change any document's `sync_state`; it only counts modified
//!   entries and updates aggregate status.
//! - Does not retry or await delivery of the emitted event.
//! - `Fn`'s sink emits only when `LAND_SYNC_STATUS_EMIT` is set in the
//!   environment; otherwise the tick still updates state and returns 0.
//!
//! Because: `SyncOnce` is private to this module because only the tick loop
//! and its tests call it.

#[path = "StartSyncTask/SyncOnce.rs"]
pub mod SyncOnce;

/// Spawns the 5 s document-sync tick loop for `Sync`.
#[cfg(not(feature = "ReactorWindSync"))]
pub(crate) async fn Fn(Sync: &WindAdvancedSync) {
	let document_sync = Sync.document_sync.clone();

	let runtime = Sync.runtime.clone();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut interval = interval(Duration::from_secs(5));

			loop {
				interval.tick().await;

				// Emit sync event - off by default. The Sky renderer has no
				// subscriber for this channel; every emit just queued behind
				// keystrokes on the shared Tauri IPC pipe. Set
				// `LAND_SYNC_STATUS_EMIT=1` to opt in for debugging / future
				// Sky consumers.
				SyncOnce::Fn(&document_sync, |Event, Payload| {
					if Hosted::Environment::Read::String(
						"LAND_SYNC_STATUS_EMIT",
					)
					.is_some()
					{
						runtime
							.Environment
							.ApplicationHandle
							.emit(Event, Payload)
							.is_ok()
					} else {
						false
					}
				});
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
}

/// Reactor mode: spawns the same 5 s timer task, but each tick sends the typed
/// `SyncTick` command to the document-sync reactor instead of locking shared
/// state. The `LAND_SYNC_STATUS_EMIT` gate is read once per task, before the
/// loop, and the Tauri emit runs after the actor reply.
#[cfg(feature = "ReactorWindSync")]
pub(crate) async fn Fn(Sync: &WindAdvancedSync) {
	let document_sync = Sync.document_sync.clone();

	let runtime = Sync.runtime.clone();

	let EmitEnabled =
		Hosted::Environment::Read::String("LAND_SYNC_STATUS_EMIT").is_some();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut interval = interval(Duration::from_secs(5));

			loop {
				interval.tick().await;

				SyncOnce::Fn(&document_sync, |Event, Payload| {
					if EmitEnabled {
						runtime
							.Environment
							.ApplicationHandle
							.emit(Event, Payload)
							.is_ok()
					} else {
						false
					}
				})
				.await;
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");
}

#[cfg(all(test, not(feature = "ReactorWindSync")))]
mod Test {
	/// A tick that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const Bound: Duration = Duration::from_secs(2);

	/// Builds a state with one modified document (`a.rs`) for the tick test.
	fn Documents() -> Arc<Mutex<DocumentSynchronization>> {
		Arc::new(Mutex::new(DocumentSynchronization {
			last_sync_time: 0,
			pending_changes: BBTreeMap::new(),
			sync_status: SyncStatus {
				conflicted_documents: 0,
				last_sync_duration_ms: 0,
				offline_documents: 0,
				synced_documents: 0,
				total_documents: 0,
			},
			synchronized_documents: BBTreeMap::from([(
				"a.rs".to_string(),
				SynchronizedDocument {
					content_hash: "0".to_string(),
					document_id: "a.rs".to_string(),
					file_path: "/tmp/a.rs".to_string(),
					last_modified: 0,
					sync_state: SyncState::Modified,
					version: 1,
				},
			)]),
		}))
	}

	/// `mountain_sync_status_update` reaches the sync task's own state holder,
	/// which reads `document_sync` to answer. Tauri delivers the event to
	/// listeners on the emitting thread, so the listener below runs inside
	/// `emit`; if the tick still holds that guard, both wait forever.
	///
	/// Asserts the tick returns 1 without deadlocking when the listener
	/// re-locks `document_sync`, and that the payload reports one document.
	#[tokio::test]
	async fn sync_tick_survives_a_listener_that_reenters_the_guard() {
		let Documents = Documents();

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		Hosted::Execution::Spawn::Thread("land-thread", 0, move || {
			let ListenerDocuments = Arc::clone(&Documents);

			let _ =
				Sender.send(SyncOnce(&Documents, |_Event, Payload: Value| {
					let Reentered =
						ListenerDocuments.lock().expect("document sync");

					let _ = Reentered.synchronized_documents.len();

					assert_eq!(Payload["total_documents"], 1);

					true
				}));
		})
		.expect("Hosted thread spawn");

		assert_eq!(
			tokio::time::timeout(Bound, Receiver)
				.await
				.expect("sync tick held document_sync across emit")
				.expect("sync tick thread panicked"),
			1
		);
	}

	use std::{
		sync::{Arc, Mutex},
		time::Duration,
	};

	use serde_json::Value;

	use super::SyncOnce::Fn as SyncOnce;
	use crate::IPC::WindAdvancedSync::Document::{
		DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
		SyncState::DocumentSyncState as SyncState,
		SyncStatus::DocumentSyncStatus as SyncStatus,
		SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
	};
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde_json::Value;
use tauri::Emitter;
use tokio::time::interval;
use bbtree::unsync::BBTreeMap;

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
