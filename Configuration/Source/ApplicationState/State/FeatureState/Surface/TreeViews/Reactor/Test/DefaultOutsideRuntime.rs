//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::TreeViews::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty snapshot and spawns nothing.
	let State = TreeViews::default();

	assert_eq!(State.Count(), 0);

	assert!(State.GetAll().is_empty());

	assert!(State.Get("explorer").is_none());

	assert!(!State.Contains("explorer"));

	// A bare handle is equally safe outside a runtime until its first write.
	let Handle = Handle::new();

	assert!(Handle.Read(|Views| Views.is_empty()));

	assert!(Handle.Snapshot().is_empty());
}

use crate::ApplicationState::State::FeatureState::Surface::TreeViews::{
	Reactor::Handle::Handle,
	SurfaceTreeViews as TreeViews,
};
