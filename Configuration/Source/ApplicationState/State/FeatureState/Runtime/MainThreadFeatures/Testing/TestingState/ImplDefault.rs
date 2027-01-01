//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::ImplDefault: ImplDefault

impl Default for TestingTestingState {
	fn default() -> Self {
		Self {
			Controllers: Registry::new(),

			Coverage: Registry::new(),

			Diffs: Registry::new(),

			DiffSubscribers: Registry::new(),

			Items: Registry::new(),

			Messages: Registry::new(),

			NextRunID: IDCounter::new(1),

			Outputs: Registry::new(),

			Profiles: Registry::new(),

			Retired: Registry::new(),

			RunConfigs: Registry::new(),

			Runs: Registry::new(),
		}
	}
}

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::TestingTestingState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::CoreIDCounterRow as IDCounter;
