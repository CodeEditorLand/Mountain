//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Test::CloneSharesState: CloneSharesState

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TestProviderState::new();

		let Original = State.Handle.clone();

		let Clone = State.Handle.clone();

		assert!(
			Arc::ptr_eq(&Original.Snapshot(), &Clone.Snapshot()),

			"clones must observe the same latest snapshot"
		);

		Original
			.InsertController(
				"c1".to_string(),

				Controller("c1", "Controller One", Some("cocoon-main")),
			)
			.await;

		assert!(Clone.ContainsController("c1"));

		assert!(Arc::ptr_eq(&Original.Snapshot(), &Clone.Snapshot()));

		Clone.InsertRun("r1".to_string(), Run("r1", "c1")).await;

		assert!(Original.Run("r1").is_some());

		assert!(Arc::ptr_eq(&Original.Snapshot(), &Clone.Snapshot()));

		Clone.RemoveController("c1").await;

		assert!(!Original.ContainsController("c1"));

		// A clone of a clone still shares the same actor and snapshot.
		let Third = Clone.clone();

		Third.RemoveRun("r1").await;

		assert!(Original.Run("r1").is_none());

		assert!(Arc::ptr_eq(&Original.Snapshot(), &Third.Snapshot()));
	});
}

use std::sync::Arc;

use crate::ApplicationState::State::TestProviderState::{
	Reactor::TestHelpers::{Controller, Run},
	StateTestProviderState as TestProviderState,
};
