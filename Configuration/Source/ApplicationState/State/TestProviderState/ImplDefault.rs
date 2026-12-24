//! # LibraryMountain::ApplicationState::State::TestProviderState::ImplDefault: ImplDefault

use std::collections::HashMap;
use crate::Environment::TestProvider::TestControllerState;
use crate::Environment::TestProvider::TestRun;
use crate::ApplicationState::State::TestProviderState::Struct;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
