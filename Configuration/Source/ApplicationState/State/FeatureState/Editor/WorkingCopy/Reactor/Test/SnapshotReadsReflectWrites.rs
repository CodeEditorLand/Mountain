//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Reactor::Test::SnapshotReadsReflectWrites: SnapshotReadsReflectWrites

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty-set snapshot and spawns nothing.
	let State = WorkingCopy::default();

	assert_eq!(State.GetDirtyCount(), 0);

	assert!(State.GetAllDirty().is_empty());

	assert!(!State.IsDirty("file:///a.rs"));

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		State.SetDirty("file:///a.rs", true).await;

		assert!(State.IsDirty("file:///a.rs"));

		assert_eq!(State.GetDirtyCount(), 1);

		assert_eq!(State.GetAllDirty(), vec!["file:///a.rs".to_string()]);

		// Marking an already dirty URI dirty again is idempotent.
		State.SetDirty("file:///a.rs", true).await;

		assert_eq!(State.GetDirtyCount(), 1);

		State.SetDirty("file:///b.rs", true).await;

		assert_eq!(State.GetDirtyCount(), 2);

		let mut Dirty = State.GetAllDirty();

		Dirty.sort();

		assert_eq!(
			Dirty,

			vec!["file:///a.rs".to_string(), "file:///b.rs".to_string()]
		);

		State.SetDirty("file:///a.rs", false).await;

		assert!(!State.IsDirty("file:///a.rs"));

		assert!(State.IsDirty("file:///b.rs"));

		assert_eq!(State.GetDirtyCount(), 1);

		assert_eq!(State.GetAllDirty(), vec!["file:///b.rs".to_string()]);

		// Marking an already clean or absent URI clean is a no-op.
		State.SetDirty("file:///a.rs", false).await;

		State.SetDirty("file:///absent.rs", false).await;

		assert_eq!(State.GetDirtyCount(), 1);

		assert_eq!(State.GetAllDirty(), vec!["file:///b.rs".to_string()]);

		// Clones share the same reactor snapshot and actor.
		let Clone = State.clone();

		Clone.SetDirty("file:///c.rs", true).await;

		assert!(State.IsDirty("file:///c.rs"));

		assert_eq!(State.GetDirtyCount(), 2);

		State.SetDirty("file:///b.rs", false).await;

		State.SetDirty("file:///c.rs", false).await;

		assert_eq!(State.GetDirtyCount(), 0);

		assert!(State.GetAllDirty().is_empty());

		assert!(!State.IsDirty("file:///b.rs"));
	});
}

use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy as WorkingCopy;
