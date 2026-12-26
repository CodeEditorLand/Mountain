//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Test::SearchLifecycleParity: SearchLifecycleParity

#[test]
fn Fn() {
	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = FeatureState::default();

		let Search = &State.Search;

		// Search ids start at 1 and are returned before incrementing.
		assert_eq!(Search.NextID().await, 1);

		assert_eq!(Search.NextID().await, 2);

		assert_eq!(Search.CurrentSearchID(), 3);

		// Register a cooperative flag; the snapshot returns the same flag the
		// walker would poll.
		let Flag =
			std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

		Search.RegisterFlag(1, Flag.clone()).await;

		assert!(
			!Search
				.CancellationFlag(1)
				.expect("registered flag")
				.load(std::sync::atomic::Ordering::Relaxed)
		);

		// Spawn a task that never finishes on its own, then register its abort
		// handle as the active search for id 1.
		let Task = tokio::spawn(async {
			std::future::pending::<()>().await;
		});

		Search.RegisterActive(1, Task.abort_handle()).await;

		assert!(Search.HasActive(1));

		// Cancel flips the flag and aborts the task.
		let Outcome = Search.Cancel(1).await;

		assert!(Outcome.FlagFound);

		assert!(Outcome.AbortFound);

		assert!(Flag.load(std::sync::atomic::Ordering::Relaxed));

		assert!(!Search.HasActive(1));

		let Joined = Task.await;

		assert!(Joined.is_err());

		assert!(Joined.expect_err("cancelled task").is_cancelled());

		// The flag remains registered until `Finish` cleans the search up.
		assert!(Search.CancellationFlag(1).is_some());

		Search.Finish(1).await;

		assert!(Search.CancellationFlag(1).is_none());

		assert!(!Search.HasActive(1));

		// Cancelling an unknown id reports neither handle and changes nothing.
		let Missing = Search.Cancel(404).await;

		assert!(!Missing.FlagFound);

		assert!(!Missing.AbortFound);

		// A cancel with only a flag registered still flips it.
		let FlagOnly =
			std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));

		Search.RegisterFlag(2, FlagOnly.clone()).await;

		let Partial = Search.Cancel(2).await;

		assert!(Partial.FlagFound);

		assert!(!Partial.AbortFound);

		assert!(FlagOnly.load(std::sync::atomic::Ordering::Relaxed));

		Search.Finish(2).await;
	});
}

use crate::ApplicationState::State::FeatureState::State::Struct as FeatureState;
