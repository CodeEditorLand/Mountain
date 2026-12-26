//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::Test::DefaultOutsideRuntime: test_default_outside_runtime

use crate::IPC::WindAdvancedSync::{
	Document::{
		ChangeType::Enum as ChangeType,
		DocumentChange::Struct as DocumentChange,
	},
	UI::WindAdvancedSync::Reactor::{
		DocumentSync::Handle::Handle as DocumentSyncHandle,
		PerformanceStats::Handle::Handle as PerformanceStatsHandle,
		RealtimeUpdates::Handle::Handle as RealtimeUpdatesHandle,
		UiState::Handle::Handle as UiStateHandle,
	},
};

#[test]
fn test_default_outside_runtime() {

	// No Tokio runtime is active here: the four handles that
	// `WindAdvancedSync::new` builds must not spawn a task, and synchronous
	// snapshot reads must work.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let Documents = DocumentSyncHandle::new();

	let Ui = UiStateHandle::new();

	let Updates = RealtimeUpdatesHandle::new();

	let Stats = PerformanceStatsHandle::new();

	assert!(Documents.Read(|State| {
		State.synchronized_documents.is_empty()

			&& State.pending_changes.is_empty()
	}));

	assert_eq!(Documents.SyncStatus().total_documents, 0);

	assert_eq!(Documents.SyncStatus().last_sync_duration_ms, 0);

	assert!(Documents.PendingChanges().is_empty());

	let Change = DocumentChange {
		change_id:"c".to_string(),

		document_id:"missing".to_string(),

		change_type:ChangeType::Update,

		content:None,

		applied:false,
	};

	assert_eq!(Documents.CheckForConflicts(&Change), Ok(()));

	assert_eq!(Ui.Read(|State| State.theme.clone()), "default");

	assert_eq!(Ui.Read(|State| State.layout.grid_layout.columns), 1);

	assert_eq!(Ui.Read(|State| State.layout.grid_layout.rows), 1);

	assert!(Ui.Read(|State| State.active_editor.is_none()));

	assert!(Updates.Read(|Manager| {
		Manager.Subscribers.is_empty() && Manager.UpdateQueue.is_empty()
	}));

	assert_eq!(Updates.Read(|Manager| Manager.LastBroadcast), 0);

	assert_eq!(Stats.Read(|Snapshot| Snapshot.connection_uptime), 0);

	assert_eq!(Stats.Read(|Snapshot| Snapshot.last_update), 0);

	// Cloning shares the not-yet-started handles and snapshots; it spawns
	// nothing either.
	let ClonedDocuments = Documents.clone();

	let ClonedUi = Ui.clone();

	let ClonedUpdates = Updates.clone();

	let ClonedStats = Stats.clone();

	assert!(
		ClonedDocuments.Read(|State| State.synchronized_documents.is_empty())
	);

	assert_eq!(ClonedUi.Read(|State| State.theme.clone()), "default");

	assert!(ClonedUpdates.Read(|Manager| Manager.UpdateQueue.is_empty()));

	assert_eq!(ClonedStats.Read(|Snapshot| Snapshot.connection_uptime), 0);
}
