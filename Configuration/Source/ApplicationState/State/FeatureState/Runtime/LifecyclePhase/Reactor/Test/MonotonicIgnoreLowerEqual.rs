//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::LifecyclePhase::Reactor::Test::MonotonicIgnoreLowerEqual: MonotonicIgnoreLowerEqual

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = Lifecycle::default();

		// The default snapshot starts at the generated `Starting` phase.
		assert_eq!(State.GetPhase(), Starting);

		// Forward transition: Starting -> Ready.
		State.SetPhase(Ready).await;

		assert_eq!(State.GetPhase(), Ready);

		// Lower and equal phases are ignored.
		State.SetPhase(Starting).await;

		assert_eq!(State.GetPhase(), Ready);

		State.SetPhase(Ready).await;

		assert_eq!(State.GetPhase(), Ready);

		State.SetPhase(0).await;

		assert_eq!(State.GetPhase(), Ready);

		// The typed `Advance` command ignores lower/equal phases and reports
		// the actual `(previous, current)` pair only on a forward move.
		assert!(State.Handle.Advance(Starting).await.is_none());

		assert!(State.Handle.Advance(Ready).await.is_none());

		let Transition =
			State.Handle.Advance(Restored).await.expect("forward transition");

		assert_eq!(Transition.Previous, Ready);

		assert_eq!(Transition.Current, Restored);

		assert_eq!(State.GetPhase(), Restored);

		// Forward again: Restored -> Eventually.
		State.SetPhase(Eventually).await;

		assert_eq!(State.GetPhase(), Eventually);

		State.SetPhase(Restored).await;

		assert_eq!(State.GetPhase(), Eventually);

		// A phase above the generated consts is a forward transition and is
		// labelled "Unknown".
		State.SetPhase(5).await;

		assert_eq!(State.GetPhase(), 5);

		assert_eq!(PhaseLabel(Starting), "Starting");

		assert_eq!(PhaseLabel(Ready), "Ready");

		assert_eq!(PhaseLabel(Restored), "Restored");

		assert_eq!(PhaseLabel(Eventually), "Eventually");

		assert_eq!(PhaseLabel(5), "Unknown");
	});
}

use crate::{
	ApplicationState::State::FeatureState::Runtime::LifecyclePhase::{
		Phase::Label as PhaseLabel,
		RuntimeLifecyclePhaseRow as Lifecycle,
	},
	Lifecycle::{Eventually, Ready, Restored, Starting},
};
