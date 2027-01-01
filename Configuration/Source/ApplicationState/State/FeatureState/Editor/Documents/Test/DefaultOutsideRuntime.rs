//! # LibraryMountain::ApplicationState::State::FeatureState::Editor::Documents::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// No Tokio runtime is entered here on purpose: `default()` must not spawn
	// a task in either storage mode.
	let State = Documents::default();

	assert_eq!(State.Count(), 0);

	assert!(State.GetAll().is_empty());

	assert!(State.GetURIs().is_empty());

	assert!(!State.Contains("file:///outside.rs"));

	assert!(State.Get("file:///outside.rs").is_none());
}

use crate::ApplicationState::State::FeatureState::Editor::Documents::EditorDocuments as Documents;
