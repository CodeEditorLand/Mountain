//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::MaxFinishedRuns: MaxFinishedRuns

/// Maximum number of finished test runs retained in `TestingState.Runs`.
pub const Const:usize = 64;

use std::{
	collections::BTreeMap,
	sync::atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use parking_lot::Mutex;

use serde_json::{Value, json};
