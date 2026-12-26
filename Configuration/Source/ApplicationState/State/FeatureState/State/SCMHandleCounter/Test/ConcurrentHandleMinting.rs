//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Test::ConcurrentHandleMinting: ConcurrentHandleMinting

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

		for _ in 0..32u32 {
			let Counter = State.SCMHandleCounter.clone();

			Writers
				.push(tokio::spawn(async move { Counter.NextHandle().await }));
		}

		let mut Handles = Vec::new();

		for Writer in Writers {
			Handles.push(Writer.await.expect("writer task"));
		}

		Handles.sort_unstable();

		assert_eq!(Handles, (1..=32).collect::<Vec<u32>>());

		assert_eq!(State.SCMHandleCounter.Current(), 33);
	});
}

use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;
