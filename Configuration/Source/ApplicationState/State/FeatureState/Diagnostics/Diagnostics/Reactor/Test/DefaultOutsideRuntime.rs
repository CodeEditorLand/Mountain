//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `default()` must be valid outside a Tokio runtime: the handle starts
	// with an empty snapshot and spawns nothing.
	let State = DiagnosticsState::default();

	assert!(State.GetAll().is_empty());

	assert!(State.GetByOwner("rustc").is_empty());

	assert!(State.GetByOwnerAndResource("rustc", "file:///a.rs").is_empty());

	// A bare handle is equally safe outside a runtime until its first write.
	let Handle = Handle::new();

	assert!(Handle.Read(|Owners| Owners.is_empty()));

	assert!(Handle.Snapshot().is_empty());
}

use crate::ApplicationState::State::FeatureState::Diagnostics::Diagnostics::{
	Reactor::Handle::Handle,
	DiagnosticsDiagnostics as DiagnosticsState,
};
