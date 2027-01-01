//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::WorkingCopy::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// No Tokio runtime is entered here on purpose: `default()` must not spawn
	// a task in either storage mode.
	let State = WorkingCopy::default();

	assert_eq!(State.GetDirtyCount(), 0);

	assert!(State.GetAllDirty().is_empty());

	assert!(!State.IsDirty("file:///outside.rs"));
}

use crate::ApplicationState::State::FeatureState::Editor::WorkingCopy::EditorWorkingCopy as WorkingCopy;
