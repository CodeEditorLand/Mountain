//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::Test::DefaultOutsideRuntime: test_default_outside_runtime

use crate::IPC::WindAdvancedSync::{
	Document::{
		ChangeType::DocumentChangeType as ChangeType,
		DocumentChange::DocumentDocumentChange as DocumentChange,
	},
	UI::WindAdvancedSync::Reactor::{
		DocumentSync::Handle::Handle as DocumentSyncHandle,
		PerformanceStats::Handle::Handle as PerformanceStatsHandle,
		RealtimeUpdates::Handle::Handle as RealtimeUpdatesHandle,
		UIState::Handle::Handle as UIStateHandle,
	},
};

#[test]
fn test_default_outside_runtime() {
	// No Tokio runtime is active here: the four handles that
	// `WindAdvancedSync::new` builds must not spawn a task, and synchronous
	// snapshot reads must work.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let Documents = DocumentSyncHandle::new();

	let UI = UIStateHandle::new();

	let Updates = RealtimeUpdatesHandle::new();

	let Stats = PerformanceStatsHandle::new();

	assert!(Documents.Read(|State| {
		State.synchronized_documents.is_empty()
			&& State.pending_changes.is_empty()
	}));

	assert_eq!(Documents.SyncStatus().total_documents, 0);

	assert_eq!(Documents.SyncStatus().last_sync_duration_ms, 0);

	assert!(Documents.PendingChanges().is_empty());

	assert_eq!(
		Documents.CheckForConflicts(&DocumentChange {
			change_id: "c".to_string(),

			document_id: "missing".to_string(),

			change_type: ChangeType::Update,

			content: None,

			applied: false,
		}),
		Ok(())
	);

	assert_eq!(UI.Read(|State| State.theme.clone()), "default");

	assert_eq!(UI.Read(|State| State.layout.grid_layout.columns), 1);

	assert_eq!(UI.Read(|State| State.layout.grid_layout.rows), 1);

	assert!(UI.Read(|State| State.active_editor.is_none()));

	assert!(Updates.Read(|Manager| {
		Manager.Subscribers.is_empty() && Manager.UpdateQueue.is_empty()
	}));

	assert_eq!(Updates.Read(|Manager| Manager.LastBroadcast), 0);

	assert_eq!(Stats.Read(|Snapshot| Snapshot.connection_uptime), 0);

	assert_eq!(Stats.Read(|Snapshot| Snapshot.last_update), 0);

	// Cloning shares the not-yet-started handles and snapshots; it spawns
	// nothing either.
	let ClonedDocuments = Documents.clone();

	assert!(
		ClonedDocuments.Read(|State| State.synchronized_documents.is_empty())
	);

	assert_eq!(UI.clone().Read(|State| State.theme.clone()), "default");

	assert!(Updates.clone().Read(|Manager| Manager.UpdateQueue.is_empty()));

	assert_eq!(Stats.clone().Read(|Snapshot| Snapshot.connection_uptime), 0);
}
