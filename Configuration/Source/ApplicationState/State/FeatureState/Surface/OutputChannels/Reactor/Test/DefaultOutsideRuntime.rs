//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::OutputChannels::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty snapshot and spawns nothing.
	let State = OutputChannels::default();

	assert_eq!(State.Count(), 0);

	assert!(State.GetAll().is_empty());

	assert!(State.Get("build").is_none());

	assert!(!State.Contains("build"));

	// A bare handle is equally safe outside a runtime until its first write.
	let Handle = Handle::new();

	assert!(Handle.Read(|Channels| Channels.is_empty()));

	assert!(Handle.Snapshot().is_empty());
}

use crate::ApplicationState::State::FeatureState::Surface::OutputChannels::{
	Reactor::Handle::Handle,
	SurfaceOutputChannels as OutputChannels,
};
