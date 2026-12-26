//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Markers::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty snapshot and spawns nothing.
	let State = MarkerState::default();

	assert!(State.GetCustomDocuments().is_empty());

	assert!(State.GetStatusBarItems().is_empty());

	// A bare handle is equally safe outside a runtime until its first write.
	let Handle = Handle::new();

	assert!(Handle.Read(|Snapshot| {
		Snapshot.ActiveCustomDocuments.is_empty()

			&& Snapshot.ActiveStatusBarItems.is_empty()

			&& Snapshot.SourceControlManagementProviders.is_empty()

			&& Snapshot.SourceControlManagementGroups.is_empty()

			&& Snapshot.SourceControlManagementResources.is_empty()

			&& Snapshot.NextSourceControlManagementProviderHandle == 1
			&& Snapshot.ActiveSourceControlManagementProvider == 0
	}));

	assert_eq!(Handle.ActiveProvider(), 0);

	assert!(!Handle.Snapshot().ActiveCustomDocuments.contains_key("missing"));
}

use crate::ApplicationState::State::FeatureState::Diagnostics::Markers::{
	Reactor::Handle::Handle,
	Struct as MarkerState,
};
