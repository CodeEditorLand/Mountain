//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn test_snapshot_reads_reflect_writes() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty-history snapshot and spawns nothing.
	let State = NavigationHistoryState::default();

	assert!(!State.CanGoBack());

	assert!(!State.CanGoForward());

	assert_eq!(State.GetStack(), Vec::<String>::new());

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// First async write lazily starts the navigation-history actor;
		// synchronous snapshot reads below observe every published value.
		State.Push("a".to_string()).await;

		State.Push("b".to_string()).await;

		assert_eq!(State.GetStack(), vec!["a".to_string(), "b".to_string()]);

		assert!(State.CanGoBack());

		assert!(!State.CanGoForward());

		// `GetStack` returns an owned clone: mutating the returned vector
		// cannot change the published snapshot.
		let mut Mutated = State.GetStack();

		Mutated.clear();

		Mutated.push("mutated".to_string());

		assert_eq!(State.GetStack(), vec!["a".to_string(), "b".to_string()]);

		// A cloned state shares the handle, so writes through the clone are
		// visible through the original.
		let Clone = State.clone();

		assert_eq!(Clone.GoBack().await, Some("a".to_string()));

		assert!(!State.CanGoBack());

		assert!(State.CanGoForward());

		assert_eq!(State.GoForward().await, Some("b".to_string()));

		assert!(Clone.CanGoBack());

		assert!(!Clone.CanGoForward());

		// Snapshots published to readers are immutable: an `Arc` taken before
		// a write still holds the old aggregate, while a new snapshot reflects
		// the write.
		let Handle = NavigationHistoryHandle::new();

		let Before = Handle.Snapshot();

		assert_eq!(Before.Index, 0);

		assert!(Before.Stack.is_empty());

		Handle.Push("h".to_string()).await;

		let After = Handle.Snapshot();

		assert_eq!(Before.Index, 0);

		assert!(Before.Stack.is_empty());

		assert_eq!(After.Index, 0);

		assert_eq!(After.Stack, vec!["h".to_string()]);

		assert_eq!(Handle.Read(|Snapshot| Snapshot.Index), 0);

		assert_eq!(Handle.Read(|Snapshot| Snapshot.Stack.len()), 1);
	});
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::{
	NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState,
	Reactor::Handle::Handle as NavigationHistoryHandle,
};
