//! # LibraryMountain::ApplicationState::State::TestProviderState::New: creates a new empty `TestProviderState`

#[cfg(not(feature = "ReactorTestProvider"))]
impl StateTestProviderState {
	/// Creates a new empty `TestProviderState`.
	pub fn new() -> Self {
		Self {
			ActiveRuns:BBTreeMap::new(),

			Controllers:BBTreeMap::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorTestProvider` mode: the handle starts with an empty snapshot and
/// spawns nothing, so `new()` stays valid outside a Tokio runtime; the actor
/// starts lazily on the first async write.
#[cfg(feature = "ReactorTestProvider")]
impl StateTestProviderState {
	/// Creates a new empty `TestProviderState` backed by a lazily started
	/// test-provider reactor handle.
	pub fn new() -> Self {
		Self {
			Handle:crate::ApplicationState::State::TestProviderState::Reactor::Handle::Handle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::State::TestProviderState::StateTestProviderState;
#[cfg(not(feature = "ReactorTestProvider"))]
use crate::Environment::TestProvider::{TestControllerState, TestRun};
