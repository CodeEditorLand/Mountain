//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::Counters: Counters

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let Counter = CounterHandle::new(1);

		assert_eq!(Counter.Peek(), 1);

		assert_eq!(Counter.Next().await, 1);

		assert_eq!(Counter.Peek(), 2);

		assert_eq!(Counter.Next().await, 2);

		assert_eq!(Counter.Peek(), 3);

		// Default matches `AtomicU64::default()`: zero.
		let Zero = CounterHandle::default();

		assert_eq!(Zero.Peek(), 0);

		assert_eq!(Zero.Next().await, 0);

		assert_eq!(Zero.Peek(), 1);

		// Concurrent `Next` through clones must mint every value exactly once.
		let Shared = CounterHandle::new(1);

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

		// Editor and Testing aggregate defaults keep the documented start-at-1
		// contract in both modes.
		let Editors = EditorState::default();

		assert_eq!(Editors.NextTabID.Peek(), 1);

		assert_eq!(Editors.NextInsetID.Peek(), 1);

		assert_eq!(Editors.NextGroupID.Peek(), 1);

		assert_eq!(Editors.NextTabID.Next().await, 1);

		assert_eq!(Editors.NextInsetID.Next().await, 1);

		assert_eq!(Editors.NextGroupID.Next().await, 1);

		assert_eq!(Editors.NextTabID.Peek(), 2);

		assert_eq!(Editors.NextInsetID.Peek(), 2);

		assert_eq!(Editors.NextGroupID.Peek(), 2);

		let Testing = TestingState::default();

		assert_eq!(Testing.NextRunID.Peek(), 1);

		assert_eq!(Testing.NextRunID.Next().await, 1);

		assert_eq!(Testing.NextRunID.Next().await, 2);

		assert_eq!(Testing.NextRunID.Peek(), 3);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::Reactor::IDCounterHandle::Handle as CounterHandle,
	Features::EditorState::FeaturesEditorState as EditorState,
	Testing::TestingState::TestingTestingState as TestingState,
};
