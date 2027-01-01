//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		let Terminal = TerminalStateDTO::Create(
			5,

			"pwsh".to_string(),

			&json!({}),

			"/bin/pwsh".to_string(),
		)
		.expect("terminal DTO");

		State.AddOrUpdate(5, Terminal).await;

		// A handle taken before a write keeps observing the old immutable
		// snapshot; the state's own reads observe the new one.
		let Before = State.GetArc(5).expect("shared snapshot handle");

		assert_eq!(Before.Title, "");

		assert!(State.UpdateTitle(5, "build".to_string()).await);

		assert_eq!(Before.Title, "");

		assert_eq!(
			State.Get(5).map(|Terminal| Terminal.Title),

			Some("build".to_string())
		);

		assert_eq!(
			State.GetArc(5).map(|Terminal| Terminal.Title.clone()),

			Some("build".to_string())
		);

		// A clone of the state shares the same snapshot cell and actor, so
		// writes through the clone are visible through the original.
		let Clone = State.clone();

		assert!(Clone.UpdateTitle(5, "test".to_string()).await);

		assert_eq!(
			State.Get(5).map(|Terminal| Terminal.Title),

			Some("test".to_string())
		);

		// `Get` and `GetAll` hand out detached DTO clones: mutating a returned
		// value never reaches the stored terminal.
		let mut Detached = State.Get(5).expect("terminal clone");

		Detached.Title = "detached".to_string();

		assert_eq!(
			State.Get(5).map(|Terminal| Terminal.Title),

			Some("test".to_string())
		);

		let mut All = State.GetAll();

		if let Some(Entry) = All.get_mut(&5) {
			Entry.Title = "also-detached".to_string();
		}

		assert_eq!(
			State.Get(5).map(|Terminal| Terminal.Title),

			Some("test".to_string())
		);

		// The shared `Arc` from `GetArc` is an immutable snapshot value: its
		// contents stay at the version that was current when it was taken.
		assert_eq!(Before.Title, "");
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
};
