//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Lifecycle::default();

		assert_eq!(State.GetPhase(), Starting);

		// Capture the initial immutable snapshot through the handle.
		let Initial = State.Handle.Snapshot();

		assert_eq!(Initial.Phase, Starting);

		State.SetPhase(Ready).await;

		assert_eq!(State.GetPhase(), Ready);

		// The previously published snapshot is immutable: it still holds the
		// old phase after the actor published a new one.
		assert_eq!(Initial.Phase, Starting);

		let ReadySnapshot = State.Handle.Snapshot();

		assert_eq!(ReadySnapshot.Phase, Ready);

		// `Read` borrows the latest snapshot directly.
		assert_eq!(State.Handle.Read(|Snapshot| Snapshot.Phase), Ready);

		// A cloned state shares the same snapshot and actor, so writes through
		// the clone are visible through the original.
		let Clone = State.clone();

		Clone.SetPhase(Restored).await;

		assert_eq!(State.GetPhase(), Restored);

		assert_eq!(State.Handle.Snapshot().Phase, Restored);

		// The earlier snapshots are still unchanged.
		assert_eq!(Initial.Phase, Starting);

		assert_eq!(ReadySnapshot.Phase, Ready);
	});
}

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::RuntimeLifecyclePhaseRow as Lifecycle,
	Lifecycle::{Ready, Restored, Starting},
};
