//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::Test::UiUpdateQueueSubscription: test_ui_update_queue_subscription

use crate::IPC::WindAdvancedSync::UI::{
	RealTimeUpdate::Struct as RealTimeUpdate,
	WindAdvancedSync::Reactor::{
		RealtimeUpdates::Handle::Handle as RealtimeUpdatesHandle,
		UiState::Handle::Handle as UiStateHandle,
	},
};

#[test]
fn test_ui_update_queue_subscription() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// ---- UI state defaults and typed replacement -------------------
		let Ui = UiStateHandle::new();

		let Initial = Ui.Snapshot();

		assert_eq!(Initial.theme, "default");

		assert!(Initial.active_editor.is_none());

		assert!(Initial.cursor_positions.is_empty());

		assert!(Initial.selection_ranges.is_empty());

		assert_eq!(Initial.layout.active_group, 0);

		assert!(Initial.layout.editor_groups.is_empty());

		assert_eq!(Initial.layout.grid_layout.rows, 1);

		assert_eq!(Initial.layout.grid_layout.columns, 1);

		assert_eq!(Initial.layout.grid_layout.cell_width, 100);

		assert_eq!(Initial.layout.grid_layout.cell_height, 100);

		assert_eq!(Initial.view_state.zoom_level, 1.0);

		assert!(Initial.view_state.sidebar_visible);

		assert!(Initial.view_state.panel_visible);

		assert!(Initial.view_state.status_bar_visible);

		let mut Next = (*Initial).clone();

		Next.active_editor = Some("editor-1".to_string());

		Next.theme = "dark".to_string();

		Next.cursor_positions.insert("editor-1".to_string(), (3, 7));

		Next.selection_ranges.insert("editor-1".to_string(), (3, 1));

		Next.view_state.zoom_level = 1.5;

		Next.view_state.panel_visible = false;

		Next.layout.editor_groups.push("editor-1".to_string());

		Ui.UpdateUIState(Next).await;

		let Updated = Ui.Snapshot();

		assert_eq!(Updated.theme, "dark");

		assert_eq!(Updated.active_editor.as_deref(), Some("editor-1"));

		assert_eq!(Updated.cursor_positions.get("editor-1"), Some(&(3, 7)));

		assert_eq!(Updated.selection_ranges.get("editor-1"), Some(&(3, 1)));

		assert_eq!(Updated.view_state.zoom_level, 1.5);

		assert!(!Updated.view_state.panel_visible);

		assert!(Updated.view_state.sidebar_visible);

		assert_eq!(Updated.layout.editor_groups, vec!["editor-1".to_string()]);

		// The earlier Arc snapshot stays immutable.
		assert_eq!(Initial.theme, "default");

		assert!(Initial.active_editor.is_none());

		assert!(Initial.layout.editor_groups.is_empty());

		// The Read closure observes the published snapshot.
		assert_eq!(Ui.Read(|State| State.theme.clone()), "dark");

		// ---- Real-time updates: subscriptions, queue, drain ------------
		let Updates = RealtimeUpdatesHandle::new();

		let Empty = Updates.Snapshot();

		assert!(Empty.Updates.is_empty());

		assert!(Empty.Subscribers.is_empty());

		assert!(Empty.UpdateQueue.is_empty());

		assert_eq!(Empty.LastBroadcast, 0);

		Updates
			.SubscribeToUpdates("target-a".to_string(), "sub-1".to_string())
			.await;

		Updates
			.SubscribeToUpdates("target-a".to_string(), "sub-2".to_string())
			.await;

		Updates
			.SubscribeToUpdates("target-b".to_string(), "sub-3".to_string())
			.await;

		assert_eq!(
			Updates
				.Read(|Manager| Manager.Subscribers.get("target-a").cloned()),

			Some(vec!["sub-1".to_string(), "sub-2".to_string()])
		);

		assert_eq!(
			Updates
				.Read(|Manager| Manager.Subscribers.get("target-b").cloned()),

			Some(vec!["sub-3".to_string()])
		);

		// The snapshot taken before subscribing is unaffected.
		assert!(Empty.Subscribers.is_empty());

		let First = RealTimeUpdate {
			Target:"target-a".to_string(),

			data:"first".to_string(),
		};

		let Second = RealTimeUpdate {
			Target:"target-b".to_string(),

			data:"second".to_string(),
		};

		Updates.QueueUpdate(First).await;

		Updates.QueueUpdate(Second).await;

		let Queued = Updates.Snapshot();

		assert_eq!(Queued.UpdateQueue.len(), 2);

		assert_eq!(Queued.UpdateQueue[0].Target, "target-a");

		assert_eq!(Queued.UpdateQueue[0].data, "first");

		assert_eq!(Queued.UpdateQueue[1].Target, "target-b");

		assert_eq!(Queued.UpdateQueue[1].data, "second");

		assert!(Queued.LastBroadcast > 0);

		assert!(Queued.Updates.is_empty());

		assert!(Empty.UpdateQueue.is_empty());

		let Stamped = Queued.LastBroadcast;

		let Drained = Updates.TakePendingUpdates().await;

		assert_eq!(Drained.len(), 2);

		assert_eq!(Drained[0].data, "first");

		assert_eq!(Drained[1].data, "second");

		let AfterDrain = Updates.Snapshot();

		assert!(AfterDrain.UpdateQueue.is_empty());

		assert_eq!(AfterDrain.LastBroadcast, Stamped);

		assert_eq!(AfterDrain.Subscribers.len(), 2);

		assert!(Updates.TakePendingUpdates().await.is_empty());
	});
}
