//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::Test::ConcurrentUpdates: test_concurrent_updates

#[test]
fn test_concurrent_updates() {
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// ---- Document sync: racing first commands and updates ----------
		let Documents = DocumentSyncHandle::new();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let Documents = Documents.clone();

			Tasks.push(tokio::spawn(async move {
				Documents
					.AddDocument(
						format!("doc-{Index}.rs"),
						format!("/tmp/doc-{Index}.rs"),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("add task");
		}

		let Snapshot = Documents.Snapshot();

		assert_eq!(Snapshot.synchronized_documents.len(), 32);

		for Index in 0..32 {
			let Doc = Snapshot
				.synchronized_documents
				.get(&format!("doc-{Index}.rs"))
				.expect("document");

			assert_eq!(Doc.version, 1);

			assert_eq!(Doc.sync_state, SyncState::Synced);

			assert_eq!(Doc.content_hash, "");

			assert_eq!(Doc.file_path, format!("/tmp/doc-{Index}.rs"));
		}

		// Each concurrent metadata update bumps its own document exactly once.
		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let Documents = Documents.clone();

			Tasks.push(tokio::spawn(async move {
				Documents
					.RecordAppliedChange(
						format!("doc-{Index}.rs"),
						"missing".to_string(),
						Some(format!("hash-{Index}")),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("apply task");
		}

		let Snapshot = Documents.Snapshot();

		for Index in 0..32 {
			let Doc = Snapshot
				.synchronized_documents
				.get(&format!("doc-{Index}.rs"))
				.expect("document");

			assert_eq!(Doc.version, 2);

			assert_eq!(Doc.content_hash, format!("hash-{Index}"));

			assert_eq!(Doc.sync_state, SyncState::Synced);
		}

		// Concurrent status recomputations serialize on the actor.
		let mut Tasks = Vec::new();

		for _ in 0..16 {
			let Documents = Documents.clone();

			Tasks.push(tokio::spawn(async move {
				Documents.UpdateSyncStatus().await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("status task");
		}

		let Status = Documents.SyncStatus();

		assert_eq!(Status.total_documents, 32);

		assert_eq!(Status.synced_documents, 32);

		assert_eq!(Status.conflicted_documents, 0);

		assert_eq!(Status.offline_documents, 0);

		// One document, 32 concurrent metadata updates: every update is
		// applied to the actor-owned state, so no version bump is lost and
		// every pending change is marked applied.
		let NowSecs = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs();

		let Shared = DocumentSyncHandle::WithState(DocumentSynchronization {
			last_sync_time: 0,

			pending_changes: BBTreeMap::from([(
				"shared.rs".to_string(),
				(0..32)
					.map(|Index| {
						DocumentChange {
							change_id: format!("c-{Index}"),

							document_id: "shared.rs".to_string(),

							change_type: ChangeType::Update,

							content: Some("content".to_string()),

							applied: false,
						}
					})
					.collect(),
			)]),

			sync_status: SyncStatus {
				conflicted_documents: 0,

				last_sync_duration_ms: 0,

				offline_documents: 0,

				synced_documents: 0,

				total_documents: 0,
			},

			synchronized_documents: BBTreeMap::from([(
				"shared.rs".to_string(),
				SynchronizedDocument {
					content_hash: "old".to_string(),

					document_id: "shared.rs".to_string(),

					file_path: "/tmp/shared.rs".to_string(),

					last_modified: NowSecs.saturating_sub(100),

					sync_state: SyncState::Modified,

					version: 1,
				},
			)]),
		});

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let Shared = Shared.clone();

			Tasks.push(tokio::spawn(async move {
				Shared
					.RecordAppliedChange(
						"shared.rs".to_string(),
						format!("c-{Index}"),
						Some(format!("hash-{Index}")),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("shared apply task");
		}

		let Final = Shared.Snapshot();

		let Doc = Final
			.synchronized_documents
			.get("shared.rs")
			.expect("shared document");

		assert_eq!(Doc.version, 33);

		assert_eq!(Doc.sync_state, SyncState::Synced);

		assert!(Doc.content_hash.starts_with("hash-"));

		let SharedChanges =
			Final.pending_changes.get("shared.rs").expect("shared changes");

		assert_eq!(SharedChanges.len(), 32);

		assert!(SharedChanges.iter().all(|Change| Change.applied));

		// ---- Real-time updates: queue, subscribe, drain ----------------
		let Updates = RealtimeUpdatesHandle::new();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let Updates = Updates.clone();

			Tasks.push(tokio::spawn(async move {
				Updates
					.QueueUpdate(RealTimeUpdate {
						Target: format!("target-{}", Index % 4),

						data: format!("payload-{Index}"),
					})
					.await;
			}));
		}

		for Index in 0..16 {
			let Updates = Updates.clone();

			Tasks.push(tokio::spawn(async move {
				Updates
					.SubscribeToUpdates(
						format!("target-{}", Index % 4),
						format!("sub-{Index}"),
					)
					.await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("updates task");
		}

		let Snapshot = Updates.Snapshot();

		assert_eq!(Snapshot.UpdateQueue.len(), 32);

		assert_eq!(
			Snapshot.Subscribers.values().map(Vec::len).sum::<usize>(),
			16
		);

		assert!(Snapshot.LastBroadcast > 0);

		// Concurrent drains: every queued update is delivered exactly once.
		let mut Tasks = Vec::new();

		for _ in 0..8 {
			let Updates = Updates.clone();

			Tasks.push(tokio::spawn(async move {
				Updates.TakePendingUpdates().await
			}));
		}

		let mut Delivered = Vec::new();

		for Task in Tasks {
			Delivered.extend(Task.await.expect("drain task"));
		}

		assert_eq!(Delivered.len(), 32);

		let mut Payloads: Vec<String> =
			Delivered.into_iter().map(|Update| Update.data).collect();

		Payloads.sort();

		let mut Expected: Vec<String> =
			(0..32).map(|Index| format!("payload-{Index}")).collect();

		Expected.sort();

		assert_eq!(Payloads, Expected);

		assert!(Updates.Read(|Manager| Manager.UpdateQueue.is_empty()));

		// ---- UI state: whole-snapshot consistency under concurrent writes -
		let UI = UIStateHandle::new();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let UI = UI.clone();

			Tasks.push(tokio::spawn(async move {
				let mut Next = (*UI.Snapshot()).clone();

				Next.theme = format!("theme-{Index}");

				Next.active_editor = Some(format!("editor-{Index}"));

				Next.cursor_positions
					.insert(format!("editor-{Index}"), (Index as u32, 0));

				UI.UpdateUIState(Next).await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("ui task");
		}

		let FinalUI = UI.Snapshot();

		let Index: usize = FinalUI
			.theme
			.trim_start_matches("theme-")
			.parse()
			.expect("theme index");

		assert_eq!(FinalUI.active_editor, Some(format!("editor-{Index}")));

		assert_eq!(
			FinalUI.cursor_positions.get(&format!("editor-{Index}")),
			Some(&(Index as u32, 0))
		);

		// ---- Performance stats: concurrent ticks all accumulate ---------
		let Stats = PerformanceStatsHandle::new();

		let mut Tasks = Vec::new();

		for _ in 0..16 {
			let Stats = Stats.clone();

			Tasks.push(tokio::spawn(async move {
				Stats.Tick().await.expect("tick payload")
			}));
		}

		let mut Uptimes = Vec::new();

		for Task in Tasks {
			Uptimes.push(
				Task.await.expect("tick task")["connection_uptime"]
					.as_u64()
					.expect("uptime"),
			);
		}

		Uptimes.sort();

		assert_eq!(
			Uptimes,
			(1..=16).map(|Step| Step * 10).collect::<Vec<u64>>()
		);

		assert_eq!(Stats.Read(|Snapshot| Snapshot.connection_uptime), 160);

		assert!(Stats.Read(|Snapshot| Snapshot.last_update) > 0);
	});
}

use std::time::{SystemTime, UNIX_EPOCH};

use bbtree::unsync::BBTreeMap;

use crate::IPC::WindAdvancedSync::{
	Document::{
		ChangeType::DocumentChangeType as ChangeType,
		DocumentChange::DocumentDocumentChange as DocumentChange,
		DocumentSynchronization::DocumentDocumentSynchronization as DocumentSynchronization,
		SyncState::DocumentSyncState as SyncState,
		SyncStatus::DocumentSyncStatus as SyncStatus,
		SynchronizedDocument::DocumentSynchronizedDocument as SynchronizedDocument,
	},
	UI::{
		RealTimeUpdate::UIRealTimeUpdate as RealTimeUpdate,
		WindAdvancedSync::Reactor::{
			DocumentSync::Handle::Handle as DocumentSyncHandle,
			PerformanceStats::Handle::Handle as PerformanceStatsHandle,
			RealtimeUpdates::Handle::Handle as RealtimeUpdatesHandle,
			UIState::Handle::Handle as UIStateHandle,
		},
	},
};
