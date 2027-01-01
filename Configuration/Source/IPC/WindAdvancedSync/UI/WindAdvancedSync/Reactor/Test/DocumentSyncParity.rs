//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::Test::DocumentSyncParity: test_document_sync_parity

use std::{
	sync::Mutex,
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;

use crate::IPC::WindAdvancedSync::{
	Document::{
		ChangeType::DocumentChangeType as ChangeType,
		DocumentChange::DocumentDocumentChange as DocumentChange,
		DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
		SyncState::DocumentSyncState as SyncState,
		SyncStatus::DocumentSyncStatus as SyncStatus,
		SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
	},
	Operations::StartSyncTask::SyncOnce::Fn as SyncOnce,
	UI::WindAdvancedSync::Reactor::DocumentSync::Handle::Handle as DocumentSyncHandle,
};

#[test]
fn test_document_sync_parity() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Now = |Offset: u64| {
			SystemTime::now()
				.duration_since(UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs()
				.saturating_sub(Offset)
		};

		let ZeroStatus = || {
			SyncStatus {
				conflicted_documents: 0,

				last_sync_duration_ms: 0,

				offline_documents: 0,

				synced_documents: 0,

				total_documents: 0,
			}
		};

		let Tracked = |ID: &str, State: SyncState, LastModified: u64| {
			SynchronizedDocument {
				content_hash: "old".to_string(),

				document_id: ID.to_string(),

				file_path: format!("/tmp/{ID}.rs"),

				last_modified: LastModified,

				sync_state: State,

				version: 2,
			}
		};

		let Change = |ID: &str, ChangeID: &str| {
			DocumentChange {
				change_id: ChangeID.to_string(),

				document_id: ID.to_string(),

				change_type: ChangeType::Update,

				content: Some("content".to_string()),

				applied: false,
			}
		};

		// ---- Defaults: empty aggregate, zeroed status -------------------
		let Empty = DocumentSyncHandle::new();

		assert_eq!(Empty.Read(|State| State.last_sync_time), 0);

		assert!(Empty.Read(|State| State.synchronized_documents.is_empty()));

		assert!(Empty.Read(|State| State.pending_changes.is_empty()));

		assert_eq!(Empty.SyncStatus().total_documents, 0);

		assert_eq!(Empty.SyncStatus().last_sync_duration_ms, 0);

		assert!(Empty.PendingChanges().is_empty());

		// ---- AddDocument -----------------------------------------------
		Empty.AddDocument("a.rs".to_string(), "/tmp/a.rs".to_string()).await;

		let Added = Empty
			.Read(|State| State.synchronized_documents.get("a.rs").cloned())
			.expect("a.rs tracked");

		assert_eq!(Added.document_id, "a.rs");

		assert_eq!(Added.file_path, "/tmp/a.rs");

		assert_eq!(Added.content_hash, "");

		assert_eq!(Added.version, 1);

		assert_eq!(Added.sync_state, SyncState::Synced);

		assert!(Added.last_modified >= Now(5));

		// AddDocument does not recompute the aggregate status.
		assert_eq!(Empty.SyncStatus().total_documents, 0);

		assert!(Empty.Snapshot().synchronized_documents.contains_key("a.rs"));

		// Re-adding replaces the entry with a fresh version-1 document.
		Empty.AddDocument("a.rs".to_string(), "/tmp/a2.rs".to_string()).await;

		let Readded = Empty
			.Read(|State| State.synchronized_documents.get("a.rs").cloned())
			.expect("a.rs tracked");

		assert_eq!(Readded.file_path, "/tmp/a2.rs");

		assert_eq!(Readded.version, 1);

		assert_eq!(Readded.content_hash, "");

		// ---- Conflict checks -------------------------------------------
		let NowSecs = Now(0);

		let Seeded = DocumentSyncHandle::WithState(DocumentSynchronization {
			last_sync_time: 0,

			pending_changes: BBTreeMap::from([
				(
					"old".to_string(),
					vec![
						DocumentChange {
							applied: false,
							..Change("old", "c1")
						},
						DocumentChange { applied: true, ..Change("old", "c2") },
					],
				),
				("other".to_string(), vec![Change("other", "c3")]),
			]),

			sync_status: SyncStatus {
				last_sync_duration_ms: 7,
				..ZeroStatus()
			},

			synchronized_documents: BBTreeMap::from([
				(
					"recent".to_string(),
					Tracked(
						"recent",
						SyncState::Modified,
						NowSecs.saturating_sub(5),
					),
				),
				(
					"old".to_string(),
					Tracked(
						"old",
						SyncState::Synced,
						NowSecs.saturating_sub(100),
					),
				),
				(
					"conflicted".to_string(),
					Tracked(
						"conflicted",
						SyncState::Conflicted,
						NowSecs.saturating_sub(100),
					),
				),
				(
					"offline".to_string(),
					Tracked(
						"offline",
						SyncState::Offline,
						NowSecs.saturating_sub(100),
					),
				),
				(
					"modified".to_string(),
					Tracked(
						"modified",
						SyncState::Modified,
						NowSecs.saturating_sub(100),
					),
				),
			]),
		});

		let Recent = Seeded
			.CheckForConflicts(&Change("recent", "x"))
			.expect_err("recent document conflicts");

		assert!(
			Recent.starts_with("Document recent was modified recently ("),
			"{Recent}"
		);

		assert!(Recent.ends_with("s ago)"), "{Recent}");

		assert_eq!(
			Seeded.CheckForConflicts(&Change("conflicted", "x")),
			Err("Document conflicted is in conflicted state".to_string())
		);

		assert_eq!(Seeded.CheckForConflicts(&Change("old", "x")), Ok(()));

		assert_eq!(Seeded.CheckForConflicts(&Change("missing", "x")), Ok(()));

		// ---- Pending changes -------------------------------------------
		let Pending = Seeded.PendingChanges();

		assert_eq!(Pending.len(), 3);

		let OldPending: Vec<(&str, bool)> = Pending
			.iter()
			.filter(|Change| Change.document_id == "old")
			.map(|Change| (Change.change_id.as_str(), Change.applied))
			.collect();

		assert_eq!(OldPending, vec![("c1", false), ("c2", true)]);

		assert!(Pending.iter().any(|Change| Change.change_id == "c3"));

		// ---- UpdateSyncStatus ------------------------------------------
		Seeded.UpdateSyncStatus().await;

		let Status = Seeded.SyncStatus();

		assert_eq!(Status.total_documents, 5);

		assert_eq!(Status.synced_documents, 1);

		assert_eq!(Status.conflicted_documents, 1);

		assert_eq!(Status.offline_documents, 1);

		// `UpdateSyncStatus` leaves `last_sync_duration_ms` untouched.
		assert_eq!(Status.last_sync_duration_ms, 7);

		assert!(Seeded.Read(|State| State.last_sync_time) >= Now(5));

		// ---- RecordAppliedChange ---------------------------------------
		Seeded
			.RecordAppliedChange(
				"old".to_string(),
				"c1".to_string(),
				Some("new-hash".to_string()),
			)
			.await;

		let Applied = Seeded.Snapshot();

		let Old =
			Applied.synchronized_documents.get("old").expect("old document");

		assert_eq!(Old.content_hash, "new-hash");

		assert_eq!(Old.version, 3);

		assert_eq!(Old.sync_state, SyncState::Synced);

		assert!(Old.last_modified >= NowSecs);

		assert!(
			Applied
				.pending_changes
				.get("old")
				.expect("old changes")
				.iter()
				.all(|Change| Change.applied)
		);

		assert!(!Applied.pending_changes["other"][0].applied);

		// No content hash: document metadata untouched, change still marked.
		Seeded
			.RecordAppliedChange(
				"modified".to_string(),
				"missing".to_string(),
				None,
			)
			.await;

		let Unchanged = Seeded.Snapshot();

		let Modified = Unchanged
			.synchronized_documents
			.get("modified")
			.expect("modified document");

		assert_eq!(Modified.content_hash, "old");

		assert_eq!(Modified.version, 2);

		assert_eq!(Modified.sync_state, SyncState::Modified);

		// Unknown document: nothing inserted, nothing else changed.
		Seeded
			.RecordAppliedChange(
				"unknown".to_string(),
				"x".to_string(),
				Some("hash".to_string()),
			)
			.await;

		assert!(!Seeded.Read(|State| {
			State.synchronized_documents.contains_key("unknown")
		}));

		// Conflicted document becomes Synced once content is applied.
		Seeded
			.RecordAppliedChange(
				"conflicted".to_string(),
				"none".to_string(),
				Some("fixed".to_string()),
			)
			.await;

		let Fixed = Seeded
			.Read(|State| {
				State.synchronized_documents.get("conflicted").cloned()
			})
			.expect("conflicted document");

		assert_eq!(Fixed.sync_state, SyncState::Synced);

		assert_eq!(Fixed.version, 3);

		assert_eq!(Fixed.content_hash, "fixed");

		// ---- SyncTick (5 s task command) -------------------------------
		let TickHandle =
			DocumentSyncHandle::WithState(DocumentSynchronization {
				last_sync_time: 0,

				pending_changes: BBTreeMap::new(),

				sync_status: SyncStatus {
					last_sync_duration_ms: 99,
					..ZeroStatus()
				},

				synchronized_documents: BBTreeMap::from([
					("m".to_string(), Tracked("m", SyncState::Modified, 1)),
					("s".to_string(), Tracked("s", SyncState::Synced, 1)),
					("c".to_string(), Tracked("c", SyncState::Conflicted, 1)),
				]),
			});

		let TickBefore = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_millis() as u64;

		let (Payload, Count) = TickHandle
			.SyncTick()
			.await
			.expect("modified documents produce a tick");

		assert_eq!(Count, 1);

		assert_eq!(Payload["total_documents"], 3);

		assert_eq!(Payload["synced_documents"], 1);

		assert_eq!(Payload["conflicted_documents"], 1);

		assert_eq!(Payload["offline_documents"], 0);

		// `SyncTick` recomputes through `CalculateSyncStatus`, resetting the
		// duration to 0.
		assert_eq!(Payload["last_sync_duration_ms"], 0);

		let TickSnapshot = TickHandle.Snapshot();

		assert_eq!(TickSnapshot.sync_status.total_documents, 3);

		assert_eq!(TickSnapshot.sync_status.synced_documents, 1);

		assert_eq!(TickSnapshot.sync_status.conflicted_documents, 1);

		assert_eq!(TickSnapshot.sync_status.offline_documents, 0);

		assert_eq!(TickSnapshot.sync_status.last_sync_duration_ms, 0);

		assert!(TickSnapshot.last_sync_time >= TickBefore);

		// The tick stamps milliseconds, not seconds.
		assert!(TickSnapshot.last_sync_time > 1_000_000_000_000);

		// The tick does not change any document's sync state.
		assert_eq!(
			TickSnapshot.synchronized_documents.get("m").expect("m").sync_state,
			SyncState::Modified
		);

		// The tick does not clear Modified state: a second tick still counts
		// the same document and returns Some again.
		let (AgainPayload, AgainCount) =
			TickHandle.SyncTick().await.expect("modified document still ticks");

		assert_eq!(AgainCount, 1);

		assert_eq!(AgainPayload["total_documents"], 3);

		// A tick with no Modified documents returns None and changes nothing.
		let NoModified = DocumentSyncHandle::new();

		NoModified
			.AddDocument("synced.rs".to_string(), "/tmp/synced.rs".to_string())
			.await;

		assert_eq!(NoModified.Read(|State| State.last_sync_time), 0);

		assert_eq!(NoModified.SyncTick().await, None);

		assert_eq!(NoModified.Read(|State| State.last_sync_time), 0);

		assert_eq!(NoModified.SyncStatus().total_documents, 0);

		// ---- SyncOnce wrapper: event name, re-entrancy, rejection ------
		let Emitted: Mutex<Vec<(String, Value)>> = Mutex::new(Vec::new());

		let Listener = TickHandle.clone();

		assert_eq!(
			SyncOnce(&TickHandle, |Event, Payload: Value| {
				// The emit runs after the actor reply, so a listener that reads
				// the handle synchronously cannot deadlock.
				let Reentered =
					Listener.Read(|State| State.synchronized_documents.len());

				assert_eq!(Reentered, 3);

				Emitted
					.lock()
					.expect("emitted")
					.push((Event.to_string(), Payload));

				true
			})
			.await,
			1
		);

		{
			let Events = Emitted.lock().expect("emitted");

			assert_eq!(Events.len(), 1);

			assert_eq!(Events[0].0, "mountain_sync_status_update");

			assert_eq!(Events[0].1["total_documents"], 3);
		}

		// A rejected emit returns 0 even though the tick updated state.
		let Rejected =
			SyncOnce(&TickHandle, |_Event, _Payload: Value| false).await;

		assert_eq!(Rejected, 0);
	});
}

use bbtree::unsync::BBTreeMap;
