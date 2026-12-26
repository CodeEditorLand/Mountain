//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {
	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty snapshot and spawns nothing.
	let State = FeatureState::default();

	assert!(State.ExternalURIOpeners.is_empty());

	assert_eq!(State.ExternalURIOpeners.len(), 0);

	assert!(
		State
			.ExternalURIOpeners
			.read(&"https".to_string(), |_, _| ())
			.is_none()
	);

	let Handle = Handle::new();

	assert!(Handle.Snapshot().ExternalURIOpeners.is_empty());
}

use crate::ApplicationState::State::FeatureState::State::{
	ExternalURIOpenersReactor::Handle::Handle,
	Struct as FeatureState,
};
