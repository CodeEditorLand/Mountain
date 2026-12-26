//! # LibraryMountain::ApplicationState::State::FeatureState::State::SCMHandleCounter::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {
	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with counter value 1 and spawns nothing.
	let State = FeatureState::default();

	assert_eq!(State.SCMHandleCounter.Current(), 1);

	assert_eq!(State.SCMHandleCounter.Snapshot().SCMHandleCounter, 1);

	let Handle = Handle::new();

	assert_eq!(Handle.Current(), 1);
}

use crate::ApplicationState::State::FeatureState::State::{
	SCMHandleCounter::Handle::Handle,
	Struct as FeatureState,
};
