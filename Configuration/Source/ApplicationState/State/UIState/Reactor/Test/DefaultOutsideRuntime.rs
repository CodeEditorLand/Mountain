//! # LibraryMountain::ApplicationState::State::UIState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty id snapshot and spawns nothing.
	let State = UIState::default();

	assert_eq!(State.Count(), 0);

	assert!(!State.Contains("missing"));

	assert!(State.GetPendingRequests().is_empty());
}

use crate::ApplicationState::State::UIState::StateUIState as UIState;
