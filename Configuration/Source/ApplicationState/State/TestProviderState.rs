//! # LibraryMountain::ApplicationState::State::TestProviderState: aggregate test-provider state
//!
//! ## Contract
//!
//! - `Struct` holds `Controllers` keyed by `ControllerIdentifier` and
//!   `ActiveRuns` keyed by `RunIdentifier`; it lives in `ApplicationState`
//!   behind a `tokio::sync::RwLock`.
//! - `new() -> Self` (and `Default`) returns a state with both maps empty.
//!
//! ## Limits
//!
//! - Nothing at this level: in-memory container with no internal locking (the
//!   caller holds the lock); completed runs are not pruned.

/// Aggregate state for the TestProvider.
///
/// Holds the registry of test controllers and currently active test runs.
/// Stored inside `ApplicationState` behind a `tokio::sync::RwLock`.
#[derive(Debug)]
pub struct Struct {
	/// Registered test controllers, keyed by `ControllerIdentifier`.
	pub Controllers:HashMap<String, TestControllerState::Struct>,

	/// Active test runs, keyed by `RunIdentifier`.
	pub ActiveRuns:HashMap<String, TestRun::Struct>,
}

pub mod New;
pub mod ImplDefault;

use std::collections::HashMap;
use crate::Environment::TestProvider::TestControllerState;
use crate::Environment::TestProvider::TestRun;
