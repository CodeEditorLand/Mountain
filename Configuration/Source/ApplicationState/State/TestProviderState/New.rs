//! # LibraryMountain::ApplicationState::State::TestProviderState::New: new

impl Struct {
	/// Creates a new empty `TestProviderState`.
	pub fn new() -> Self {
		Self { ActiveRuns:HashMap::new(), Controllers:HashMap::new() }
	}
}

use std::collections::HashMap;

use crate::{
	ApplicationState::State::TestProviderState::Struct,
	Environment::TestProvider::{TestControllerState, TestRun},
};
