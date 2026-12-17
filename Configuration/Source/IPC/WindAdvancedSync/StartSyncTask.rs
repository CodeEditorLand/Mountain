//! Spawn the background document-synchronization task: every 5 seconds,
//! recompute sync status for modified documents and optionally emit
//! `mountain_sync_status_update` (gated by `LAND_SYNC_STATUS_EMIT`).
//!
//! The tick updates the state and clones its status while the `document_sync`
//! guard is held, drops the guard, and only then emits: Tauri delivers an event
//! to Rust listeners on the emitting thread, so a listener that re-enters
//! `document_sync` would otherwise deadlock against the tick's own guard.
//! Implementation detail: `SyncOnce` is read by `Fn` alone (the tests read it
//! through `super`), so it lives here rather than at its own address.

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use serde_json::Value;
use tauri::Emitter;
use tokio::time::interval;

use crate::{
	IPC::WindAdvancedSync::{
		DocumentSynchronization,
		SyncState,
		WindAdvancedSync,
	},
	dev_log,
};

pub(crate) async fn Fn(Sync:&WindAdvancedSync) {
	let document_sync = Sync.document_sync.clone();

	let runtime = Sync.runtime.clone();

	tokio::spawn(async move {
		let mut interval = interval(Duration::from_secs(5));

		loop {
			interval.tick().await;

			// Emit sync event - off by default. The Sky renderer has no
			// subscriber for this channel; every emit just queued behind
			// keystrokes on the shared Tauri IPC pipe. Set
			// `LAND_SYNC_STATUS_EMIT=1` to opt in for debugging / future Sky
			// consumers.
			SyncOnce(&document_sync, |Event, Payload| {
				if std::env::var("LAND_SYNC_STATUS_EMIT").is_ok() {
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
	});
}

/// One synchronization tick: mark every modified document synchronized and
/// emit `mountain_sync_status_update`.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn` passes the Tauri
/// handle's `emit` behind the environment gate, the tests pass a listener that
/// re-enters the state.
///
/// Returns the number of documents the tick synchronized.
fn SyncOnce<F>(
	DocumentSync:&Arc<Mutex<DocumentSynchronization>>,

	Emit:F,
) -> usize
where
	F: Fn(&str, Value) -> bool, {
	let Payload:Option<(Value, usize)> = {
		let Ok(mut Sync) = DocumentSync.lock() else {
			return 0;
		};

		let ModifiedDocuments:Vec<String> = Sync
			.synchronized_documents
			.iter()
			.filter(|(_, Document)| Document.sync_state == SyncState::Modified)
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
			Sync.last_sync_time = SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_millis() as u64;

			// Update sync status
			Sync.sync_status = WindAdvancedSync::calculate_sync_status(
				&Sync.synchronized_documents,
			);

			let Status =
				serde_json::to_value(&Sync.sync_status).unwrap_or(Value::Null);

			Some((Status, ModifiedDocuments.len()))
		}
	};

	match Payload {
		Some((Payload, Count)) => {
			if Emit("mountain_sync_status_update", Payload) { Count } else { 0 }
		},

		None => 0,
	}
}

#[cfg(test)]
mod Test {

	use std::{
		collections::HashMap,
		sync::{Arc, Mutex},
		time::Duration,
	};

	use serde_json::Value;

	use super::SyncOnce;
	use crate::IPC::WindAdvancedSync::{
		DocumentSynchronization,
		SyncState,
		SyncStatus,
		SynchronizedDocument,
	};

	/// A tick that holds the guard across `emit` blocks forever, so the bound
	/// is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn Documents() -> Arc<Mutex<DocumentSynchronization>> {
		Arc::new(Mutex::new(DocumentSynchronization {
			synchronized_documents:HashMap::from([(
				"a.rs".to_string(),
				SynchronizedDocument {
					document_id:"a.rs".to_string(),
					file_path:"/tmp/a.rs".to_string(),
					last_modified:0,
					content_hash:"0".to_string(),
					sync_state:SyncState::Modified,
					version:1,
				},
			)]),
			pending_changes:HashMap::new(),
			last_sync_time:0,
			sync_status:SyncStatus {
				total_documents:0,
				synced_documents:0,
				conflicted_documents:0,
				offline_documents:0,
				last_sync_duration_ms:0,
			},
		}))
	}

	/// `mountain_sync_status_update` reaches the sync task's own state holder,
	/// which reads `document_sync` to answer. Tauri delivers the event to
	/// listeners on the emitting thread, so the listener below runs inside
	/// `emit`; if the tick still holds that guard, both wait forever.
	#[tokio::test]
	async fn sync_tick_survives_a_listener_that_reenters_the_guard() {
		let Documents = Documents();

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerDocuments = Arc::clone(&Documents);

			let Count = SyncOnce(&Documents, |_Event, Payload:Value| {
				let Reentered =
					ListenerDocuments.lock().expect("document sync");

				let _ = Reentered.synchronized_documents.len();

				assert_eq!(Payload["total_documents"], 1);

				true
			});

			let _ = Sender.send(Count);
		});

		let Count = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect("sync tick held document_sync across emit")
			.expect("sync tick thread panicked");

		assert_eq!(Count, 1);
	}
}
