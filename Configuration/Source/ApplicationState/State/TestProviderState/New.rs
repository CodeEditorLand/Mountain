//! # LibraryMountain::ApplicationState::State::TestProviderState::New: new

use std::collections::HashMap;
use crate::Environment::TestProvider::TestControllerState;
use crate::Environment::TestProvider::TestRun;
use crate::ApplicationState::State::TestProviderState::Struct;

impl Struct {
	/// Creates a new empty `TestProviderState`.
	pub fn new() -> Self {
		Self { ActiveRuns:HashMap::new(), Controllers:HashMap::new() }
	}
}
