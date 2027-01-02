//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::New: creates a counter starting at `Start`

impl Legacy {
	/// Creates a counter starting at `Start`.
	pub fn new(Start: u64) -> Self { Self { Value: AtomicU64::new(Start) } }
}

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Legacy;
