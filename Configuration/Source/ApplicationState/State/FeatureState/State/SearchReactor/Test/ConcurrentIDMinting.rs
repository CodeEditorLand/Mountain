//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Test::ConcurrentIDMinting: ConcurrentIDMinting

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// All writers race the very first write, so they race the lazy actor
		// start as well as each other's typed commands.
		let State = FeatureState::default();

		let mut Writers = Vec::new();

		for Index in 0..32u64 {
			let Search = State.Search.clone();

			Writers.push(tokio::spawn(async move {
				let ID = Search.NextID().await;

				Search
					.RegisterFlag(
						ID,
						std::sync::Arc::new(
							std::sync::atomic::AtomicBool::new(false),
						),
					)
					.await;

				ID
			}));
		}

		let mut IDs = Vec::new();

		for Writer in Writers {
			IDs.push(Writer.await.expect("writer task"));
		}

		IDs.sort_unstable();

		assert_eq!(IDs, (1..=32).collect::<Vec<u64>>());

		assert_eq!(State.Search.CurrentSearchID(), 33);

		assert_eq!(State.Search.Snapshot().SearchCancellationFlags.len(), 32);

		for ID in 1..=32u64 {
			assert!(State.Search.CancellationFlag(ID).is_some());

			State.Search.Finish(ID).await;
		}

		assert!(State.Search.Snapshot().SearchCancellationFlags.is_empty());
	});
}

use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;
