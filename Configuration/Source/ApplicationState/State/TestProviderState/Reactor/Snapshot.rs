//! # LibraryMountain::ApplicationState::State::TestProviderState::Reactor::Snapshot: immutable test-provider snapshot
//!
//! ## Contract
//!
//! - Holds the registered controllers keyed by `ControllerIdentifier` and the
//!   active runs keyed by `RunIdentifier`, mirroring the default state maps.
//! - Snapshots are immutable once published: the actor clones its owned state
//!   and publishes a fresh `Arc` after every mutation.
//!
//! ## Limits
//!
//! - Nothing at this level: plain in-memory maps; completed runs are not pruned
//!   automatically.

/// Immutable snapshot of the test-provider aggregate state.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
	/// Registered test controllers, keyed by `ControllerIdentifier`.
	pub Controllers: bbtree::unsync::BBTreeMap<
		String,
		TestControllerState::TestProviderTestControllerState,
	>,

	/// Active test runs, keyed by `RunIdentifier`.
	pub ActiveRuns:
		bbtree::unsync::BBTreeMap<String, TestRun::TestProviderTestRun>,
}

use crate::Environment::TestProvider::{TestControllerState, TestRun};
