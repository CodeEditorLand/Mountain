//! # LibraryMountain::ApplicationState::State::TestProviderState: aggregate test-provider state
//!
//! ## Contract
//!
//! - Default mode: `StateTestProviderState` holds `Controllers` keyed by
//!   `ControllerIdentifier` and `ActiveRuns` keyed by `RunIdentifier`; it lives
//!   in `ApplicationState` behind a `tokio::sync::RwLock`.
//! - `ReactorTestProvider` mode: `StateTestProviderState` holds a cheaply
//!   cloneable `Reactor::Handle::Handle`. The handle publishes immutable
//!   snapshots through `Reactor::Latest` and sends typed commands to a lazily
//!   started per-aggregate actor that solely owns the controllers and active
//!   runs.
//! - `new() -> Self` (and `Default`) returns a state with both maps empty and
//!   spawns nothing, so it is safe to construct outside a Tokio runtime.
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
pub struct StateTestProviderState {
	/// Registered test controllers, keyed by `ControllerIdentifier`.
	#[cfg(not(feature = "ReactorTestProvider"))]
	pub Controllers: bbtree::unsync::BBTreeMap<
		String,
		TestControllerState::TestProviderTestControllerState,
	>,

	/// Active test runs, keyed by `RunIdentifier`.
	#[cfg(not(feature = "ReactorTestProvider"))]
	pub ActiveRuns:
		bbtree::unsync::BBTreeMap<String, TestRun::TestProviderTestRun>,

	/// `ReactorTestProvider` mode: handle to the typed test-provider reactor,
	/// which solely owns the controllers and active runs after start.
	#[cfg(feature = "ReactorTestProvider")]
	pub Handle: Reactor::Handle::Handle,

	/// Typed provider-registration broker: one owner per test controller and
	/// follow-up provider key.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod New;

pub mod ImplDefault;

/// Typed test-provider reactor (only compiled under `ReactorTestProvider`).
#[cfg(feature = "ReactorTestProvider")]
pub mod Reactor;

#[cfg(not(feature = "ReactorTestProvider"))]
#[cfg(not(feature = "ReactorTestProvider"))]
use crate::Environment::TestProvider::{TestControllerState, TestRun};
