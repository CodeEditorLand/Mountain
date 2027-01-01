//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `EditorState::default()` must be valid outside a Tokio runtime: every
	// registry handle starts with an empty snapshot and every counter handle
	// starts at 1, spawning nothing until an async write.
	let State = EditorState::default();

	assert!(State.Tabs.IsEmpty());

	assert!(State.Groups.IsEmpty());

	assert!(State.Insets.IsEmpty());

	assert!(State.DecorationTypes.IsEmpty());

	assert!(State.TextEditors.IsEmpty());

	assert!(State.DiffInformation.IsEmpty());

	assert_eq!(State.Tabs.Len(), 0);

	assert_eq!(State.Tabs.Get("tab-1"), None);

	assert_eq!(State.NextTabID.Peek(), 1);

	assert_eq!(State.NextInsetID.Peek(), 1);

	assert_eq!(State.NextGroupID.Peek(), 1);
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::FeaturesEditorState as EditorState;
