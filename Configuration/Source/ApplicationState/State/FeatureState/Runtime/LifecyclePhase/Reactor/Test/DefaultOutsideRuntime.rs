//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// No Tokio runtime is active here: `default()` must not spawn a task and
	// synchronous snapshot reads must work.
	assert!(tokio::runtime::Handle::try_current().is_err());

	let State = Lifecycle::default();

	assert_eq!(State.GetPhase(), Starting);

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		// The first async write lazily starts the actor; snapshot reads below
		// observe the published transition.
		State.SetPhase(Ready).await;

		assert_eq!(State.GetPhase(), Ready);

		// The shared `PhaseNotify` handle is usable in both modes.
		let Notify = State.PhaseNotify.clone();

		let mut Waiter = tokio::spawn(async move {
			Notify.notified().await;
		});

		for _ in 0..8 {
			tokio::task::yield_now().await;
		}

		State.SetPhase(Restored).await;

		tokio::time::timeout(std::time::Duration::from_secs(1), &mut Waiter)
			.await
			.expect("waiter woken")
			.expect("waiter task");
	});
}

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::RuntimeLifecyclePhaseRow as Lifecycle,
	Lifecycle::{Ready, Restored, Starting},
};
