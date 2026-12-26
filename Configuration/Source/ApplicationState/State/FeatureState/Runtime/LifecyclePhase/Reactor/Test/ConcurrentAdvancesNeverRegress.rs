//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Test::ConcurrentAdvancesNeverRegress: ConcurrentAdvancesNeverRegress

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
		let State = Lifecycle::default();

		let Observer = State.clone();

		let Reader = tokio::spawn(async move {
			let mut Highest = 0u8;

			for _ in 0..256 {
				let Seen = Observer.GetPhase();

				assert!(
					Seen >= Highest,

					"phase regressed from {} to {}",

					Highest,

					Seen
				);

				Highest = Seen;

				tokio::task::yield_now().await;
			}

			Highest
		});

		let mut Writers = Vec::new();

		for Index in 0..32usize {
			let State = State.clone();

			// Requests span every known phase including lower and equal ones,
			// in an order that would regress a non-monotonic store.
			let Requested = match Index % 6 {
				0 => Starting,
				1 => Ready,
				2 => Restored,
				3 => Eventually,
				4 => Restored,
				_ => Ready,
			};

			Writers.push(tokio::spawn(async move {
				if Index % 2 == 0 {
					State.SetPhase(Requested).await;
				} else if let Some(Transition) =
					State.Handle.Advance(Requested).await
				{
					assert_eq!(Transition.Current, Requested);

					assert!(Transition.Previous < Transition.Current);
				}

				// Once the write resolves the published phase is at least the
				// requested one; ignored lower/equal requests are already
				// covered by the current phase.
				assert!(State.GetPhase() >= Requested);
			}));
		}

		for Writer in Writers {
			Writer.await.expect("writer task");
		}

		// Some writer requested the highest known phase, so the final phase is
		// Eventually; no later lower or equal request moved it back.
		assert_eq!(State.GetPhase(), Eventually);

		let HighestObserved = Reader.await.expect("reader task");

		assert!(HighestObserved <= Eventually);
	});
}

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Struct as Lifecycle,
	Lifecycle::{Eventually, Ready, Restored, Starting},
};
