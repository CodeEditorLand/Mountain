//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::NavigationHistory::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn test_concurrent_updates() {
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other. Every push appends at the active end,
		// so no push may be lost or clobber another writer's entry.
		let State = NavigationHistoryState::default();

		let mut Tasks = Vec::new();

		for Index in 0..32 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move {
				State.Push(format!("file:///uri{Index}.rs")).await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("push task");
		}

		let mut Stack = State.GetStack();

		assert_eq!(Stack.len(), 32);

		Stack.sort();

		let mut Expected: Vec<String> =
			(0..32).map(|Index| format!("file:///uri{Index}.rs")).collect();

		Expected.sort();

		assert_eq!(Stack, Expected);

		assert!(State.CanGoBack());

		assert!(!State.CanGoForward());

		// 40 concurrent back steps from index 31: the actor serializes them,
		// so exactly 31 succeed and 9 are refused at the start.
		let mut Tasks = Vec::new();

		for _ in 0..40 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move { State.GoBack().await }));
		}

		let mut Stepped = 0usize;

		for Task in Tasks {
			if Task.await.expect("back task").is_some() {
				Stepped += 1;
			}
		}

		assert_eq!(Stepped, 31);

		assert!(!State.CanGoBack());

		assert!(State.CanGoForward());

		// 40 concurrent forward steps from index 0: exactly 31 succeed and 9
		// are refused at the end.
		let mut Tasks = Vec::new();

		for _ in 0..40 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move { State.GoForward().await }));
		}

		let mut Stepped = 0usize;

		for Task in Tasks {
			if Task.await.expect("forward task").is_some() {
				Stepped += 1;
			}
		}

		assert_eq!(Stepped, 31);

		assert!(State.CanGoBack());

		assert!(!State.CanGoForward());

		let mut CurrentStack = State.GetStack();

		assert_eq!(CurrentStack.len(), 32);

		CurrentStack.sort();

		assert_eq!(CurrentStack, Expected);

		// Concurrent clears are serialized by the actor; every clear completes
		// and a subsequent push starts fresh.
		let mut Tasks = Vec::new();

		for _ in 0..8 {
			let State = State.clone();

			Tasks.push(tokio::spawn(async move { State.Clear().await }));
		}

		for Task in Tasks {
			Task.await.expect("clear task");
		}

		assert_eq!(State.GetStack(), Vec::<String>::new());

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());

		State.Push("file:///fresh.rs".to_string()).await;

		assert_eq!(State.GetStack(), vec!["file:///fresh.rs".to_string()]);

		assert!(!State.CanGoBack());

		assert!(!State.CanGoForward());
	});
}

use crate::ApplicationState::State::FeatureState::Editor::NavigationHistory::NavigationHistoryState::NavigationHistoryNavigationHistoryStateRow as NavigationHistoryState;
