//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Reactor::Test::Counters: Counters

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = NotebookState::default();

		// Every notebook-state counter starts at 1 and mints contiguous values.
		let Counters:Vec<(&str, &IDCounter)> = vec![
			("NextEditorID", &State.NextEditorID),
			("NextDocumentID", &State.NextDocumentID),
			("NextMessagingID", &State.NextMessagingID),
		];

		assert_eq!(
			Counters.len(),

			3,

			"every notebook-state counter must be covered"
		);

		for (Name, Counter) in &Counters {
			assert_eq!(Counter.Peek(), 1, "{Name}: starts at 1");

			assert_eq!(Counter.Next().await, 1, "{Name}: first mint");

			assert_eq!(Counter.Next().await, 2, "{Name}: second mint");

			assert_eq!(Counter.Peek(), 3, "{Name}: peek after mint");
		}

		// Counters are independent: a fresh state mints 1 from each.
		let Fresh = NotebookState::default();

		let FreshCounters:Vec<(&str, &IDCounter)> = vec![
			("NextEditorID", &Fresh.NextEditorID),
			("NextDocumentID", &Fresh.NextDocumentID),
			("NextMessagingID", &Fresh.NextMessagingID),
		];

		for (Name, Counter) in &FreshCounters {
			assert_eq!(
				Counter.Next().await,

				1,

				"{Name}: independent first mint"
			);
		}

		// Concurrent mints through cloned handles must mint every value exactly
		// once.
		let Shared = IDCounter::new(1);

		let mut Tasks = Vec::new();

		for _ in 0..64 {
			let Shared = Shared.clone();

			Tasks.push(tokio::spawn(async move { Shared.Next().await }));
		}

		let mut Minted = Vec::new();

		for Task in Tasks {
			Minted.push(Task.await.expect("counter task"));
		}

		Minted.sort_unstable();

		assert_eq!(Minted, (1..=64).collect::<Vec<u64>>());

		assert_eq!(Shared.Peek(), 65);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::IDCounter::CoreIDCounterRow as IDCounter,
	Features::NotebookState::FeaturesNotebookState as NotebookState,
};
