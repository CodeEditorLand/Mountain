//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `TestingState::default()` must be valid outside a Tokio runtime: every
	// registry handle starts with an empty snapshot and `NextRunID` starts at
	// 1, spawning nothing until an async write.
	let State = TestingState::default();

	assert!(State.Controllers.IsEmpty());

	assert!(State.Items.IsEmpty());

	assert!(State.Runs.IsEmpty());

	assert!(State.Profiles.IsEmpty());

	assert!(State.RunConfigs.IsEmpty());

	assert!(State.Outputs.IsEmpty());

	assert!(State.Coverage.IsEmpty());

	assert!(State.Messages.IsEmpty());

	assert!(State.Diffs.IsEmpty());

	assert!(State.Retired.IsEmpty());

	assert!(State.DiffSubscribers.IsEmpty());

	assert_eq!(State.Runs.Len(), 0);

	assert_eq!(State.Runs.Get("test-run-1"), None);

	assert_eq!(State.NextRunID.Peek(), 1);
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::TestingTestingState as TestingState;
