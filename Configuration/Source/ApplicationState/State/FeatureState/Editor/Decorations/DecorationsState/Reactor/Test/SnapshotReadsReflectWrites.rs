//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = DecorationsState::default();

		let Handle = &State.Entries;

		// Before any write the published snapshot is empty.
		let Initial = Handle.Snapshot();

		assert!(Initial.is_empty());

		// First async write lazily starts the actor; snapshot reads below
		// observe the published entries.
		State.SetDecoration("file:///build.rs", json!({ "badge":"1" })).await;

		assert_eq!(State.GetAll().len(), 1);

		assert_eq!(
			State.GetDecoration("file:///build.rs"),

			Some(json!({ "badge":"1" }))
		);

		// An already-taken snapshot stays immutable after later writes.
		let BeforeUpdate = Handle.Snapshot();

		State.SetDecoration("file:///build.rs", json!({ "badge":"2" })).await;

		assert_eq!(BeforeUpdate.len(), 1);

		assert_eq!(
			BeforeUpdate.get("file:///build.rs"),

			Some(&json!({ "badge":"1" }))
		);

		assert_eq!(
			State.GetDecoration("file:///build.rs"),

			Some(json!({ "badge":"2" }))
		);

		// The previous snapshot reference stays empty after the first write.
		assert!(Initial.is_empty());

		// Clearing publishes a new empty snapshot; earlier snapshots are
		// unchanged.
		let BeforeClear = Handle.Snapshot();

		State.ClearDecoration("file:///build.rs").await;

		assert!(State.GetAll().is_empty());

		assert!(State.GetDecoration("file:///build.rs").is_none());

		assert_eq!(
			BeforeClear.get("file:///build.rs"),

			Some(&json!({ "badge":"2" }))
		);

		assert!(Handle.Read(|Entries| Entries.is_empty()));
	});
}

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Editor::Decorations::DecorationsState::DecorationsDecorationsState as DecorationsState;
