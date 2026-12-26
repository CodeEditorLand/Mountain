//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `new()`/`default()` must be valid outside a Tokio runtime: the handle
	// starts with an empty snapshot and spawns nothing.
	let State = TestProviderState::default();

	assert!(State.Handle.Controllers().is_empty());

	assert!(State.Handle.ActiveRuns().is_empty());

	// A bare handle is equally safe outside a runtime until its first write.
	let Handle = Handle::new();

	assert!(Handle.Read(|Snapshot| {
		Snapshot.Controllers.is_empty() && Snapshot.ActiveRuns.is_empty()
	}));

	assert!(Handle.Controller("missing").is_none());

	assert!(Handle.Run("missing").is_none());

	assert!(!Handle.ContainsController("missing"));

	assert!(Handle.Controllers().is_empty());

	assert!(Handle.ActiveRuns().is_empty());

	assert!(!Handle.Snapshot().Controllers.contains_key("missing"));

	let Constructed = TestProviderState::new();

	assert!(!Constructed.Handle.ContainsController("missing"));
}

use crate::ApplicationState::State::TestProviderState::{
	Reactor::Handle::Handle,
	Struct as TestProviderState,
};
