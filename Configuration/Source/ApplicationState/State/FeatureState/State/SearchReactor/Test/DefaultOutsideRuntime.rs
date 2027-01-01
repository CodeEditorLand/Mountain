//! # LibraryMountain::ApplicationState::State::FeatureState::State::SearchReactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with empty maps, the next search id at 1 and spawns nothing.
	let State = FeatureState::default();

	assert_eq!(State.Search.CurrentSearchID(), 1);

	assert!(State.Search.CancellationFlag(1).is_none());

	assert!(!State.Search.HasActive(1));

	assert!(State.Search.Snapshot().ActiveSearches.is_empty());

	assert!(State.Search.Snapshot().SearchCancellationFlags.is_empty());

	let Handle = Handle::new();

	assert_eq!(Handle.Snapshot().SearchIDCounter, 1);

	assert!(Handle.Snapshot().ActiveSearches.is_empty());
}

use crate::ApplicationState::State::FeatureState::State::{
	SearchReactor::Handle::Handle,
	FeatureStateStateRow as FeatureState,
};
