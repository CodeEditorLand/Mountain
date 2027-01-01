//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// Construction must be valid outside a Tokio runtime: handles start with
	// empty snapshots and spawn nothing until an async write.
	let State = Registry::default();

	assert!(State.IsEmpty());

	assert_eq!(State.Len(), 0);

	assert_eq!(State.Get("missing"), None);

	assert!(!State.Contains("missing"));

	assert!(State.Keys().is_empty());

	assert!(State.Values().is_empty());

	assert!(State.Snapshot().is_empty());

	assert_eq!(State.Read(|Map| Map.len()), 0);

	assert_eq!(IDCounter::new(1).Peek(), 1);

	assert_eq!(IDCounter::default().Peek(), 0);

	let Editors = EditorState::default();

	assert!(Editors.Tabs.IsEmpty());

	assert!(Editors.Groups.IsEmpty());

	assert!(Editors.Insets.IsEmpty());

	assert!(Editors.DecorationTypes.IsEmpty());

	assert!(Editors.TextEditors.IsEmpty());

	assert!(Editors.DiffInformation.IsEmpty());

	assert_eq!(Editors.NextTabID.Peek(), 1);

	assert_eq!(Editors.NextInsetID.Peek(), 1);

	assert_eq!(Editors.NextGroupID.Peek(), 1);

	let Testing = TestingState::default();

	assert!(Testing.Controllers.IsEmpty());

	assert!(Testing.Items.IsEmpty());

	assert!(Testing.Runs.IsEmpty());

	assert!(Testing.Profiles.IsEmpty());

	assert!(Testing.RunConfigs.IsEmpty());

	assert!(Testing.Outputs.IsEmpty());

	assert!(Testing.Coverage.IsEmpty());

	assert!(Testing.Messages.IsEmpty());

	assert!(Testing.Diffs.IsEmpty());

	assert!(Testing.Retired.IsEmpty());

	assert!(Testing.DiffSubscribers.IsEmpty());

	assert_eq!(Testing.NextRunID.Peek(), 1);

	let Aggregate = MainThreadState::default();

	assert!(Aggregate.Editors.Tabs.IsEmpty());

	assert!(Aggregate.Testing.Runs.IsEmpty());

	assert_eq!(Aggregate.Testing.NextRunID.Peek(), 1);
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::{
		IDCounter::CoreIDCounterRow as IDCounter,
		Registry::CoreRegistryRowType as Registry,
		State::CoreStateRow as MainThreadState,
	},
	Features::EditorState::FeaturesEditorState as EditorState,
	Testing::TestingState::TestingTestingState as TestingState,
};
