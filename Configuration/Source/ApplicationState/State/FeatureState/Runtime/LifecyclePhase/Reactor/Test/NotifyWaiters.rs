//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Test::NotifyWaiters: NotifyWaiters

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Lifecycle::default();

		let Notify = State.PhaseNotify.clone();

		let Observer = State.clone();

		let mut Waiter = tokio::spawn(async move {
			Notify.notified().await;

			Observer.GetPhase()
		});

		// Let the waiter task register on `notified()` before any write;
		// `notify_waiters` stores no permit for later waiters.
		for _ in 0..8 {
			tokio::task::yield_now().await;
		}

		// An ignored (lower/equal) phase must not wake waiters.
		assert!(
			tokio::time::timeout(
				std::time::Duration::from_millis(50),

				&mut Waiter
			)
			.await
			.is_err()
		);

		// A real forward transition wakes the registered waiter, and the new
		// snapshot is already visible when it resumes.
		State.SetPhase(Ready).await;

		assert_eq!(
			tokio::time::timeout(
				std::time::Duration::from_secs(1),

				&mut Waiter,
			)
			.await
			.expect("waiter woken by forward transition")
			.expect("waiter task"),

			Ready
		);

		assert_eq!(State.GetPhase(), Ready);

		// A fresh waiter registered after the advance is woken by the next
		// forward transition only.
		let Notify = State.PhaseNotify.clone();

		let Observer = State.clone();

		let mut Second = tokio::spawn(async move {
			Notify.notified().await;

			Observer.GetPhase()
		});

		for _ in 0..8 {
			tokio::task::yield_now().await;
		}

		State.SetPhase(Restored).await;

		assert_eq!(
			tokio::time::timeout(
				std::time::Duration::from_secs(1),

				&mut Second,
			)
			.await
			.expect("second waiter woken by forward transition")
			.expect("second waiter task"),

			Restored
		);
	});
}

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::RuntimeLifecyclePhaseRow as Lifecycle,
	Lifecycle::{Ready, Restored},
};
