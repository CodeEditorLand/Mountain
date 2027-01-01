//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with empty snapshots and spawns nothing.
	let State = WebviewState::default();

	assert_eq!(State.Count(), 0);

	assert!(State.GetAll().is_empty());

	assert!(State.Get("panel").is_none());

	assert!(!State.Contains("panel"));

	assert!(State.GetHTML("panel").is_none());

	assert_eq!(State.ViewProviderCount(), 0);

	assert_eq!(State.SerializerCount(), 0);

	assert!(State.GetRuntime("panel").is_none());

	assert!(State.GetClusters().is_empty());

	// A bare handle is equally safe outside a runtime until its first write.
	let Handle = Handle::new();

	assert!(Handle.Read(|Tables| {
		Tables.ActiveWebviews.is_empty()

			&& Tables.ViewProviders.is_empty()

			&& Tables.Serializers.is_empty()

			&& Tables.Runtime.is_empty()
	}));

	assert!(Handle.Snapshot().ActiveWebviews.is_empty());
}

use crate::ApplicationState::State::FeatureState::Surface::Webviews::WebviewState::{
	Reactor::Handle::Handle,
	WebviewsWebviewState as WebviewState,
};
