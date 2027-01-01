//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState: TestingState

/// Testing registries: controllers, item tree, runs, profiles and run payloads.
pub struct TestingTestingState {
	/// Controller id -> `{ label, capabilities, ... }`.
	pub Controllers: Registry,

	/// Test id -> test item snapshot.
	pub Items: Registry,

	/// Run id -> `{ controllerID, profileId, status, results, tasks, ... }`.
	pub Runs: Registry,

	/// `controllerID/profileId` -> published run profile.
	pub Profiles: Registry,

	/// `controllerID/profileId` -> run configuration.
	pub RunConfigs: Registry,

	/// Run id -> array of output entries.
	pub Outputs: Registry,

	/// Run id -> array of coverage entries.
	pub Coverage: Registry,

	/// Run id -> array of test messages.
	pub Messages: Registry,

	/// Controller id -> array of test diff operations.
	pub Diffs: Registry,

	/// Test id -> retirement marker.
	pub Retired: Registry,

	/// Diff-subscription state (`"active"` -> boolean).
	pub DiffSubscribers: Registry,

	/// Monotonic test-run id counter.
	pub NextRunID: IDCounter,
}

pub mod ImplDefault;

pub mod RetainFinishedRuns;

/// Testing-state reactor tests (only compiled under `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod Reactor;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::CoreIDCounterRow as IDCounter;
