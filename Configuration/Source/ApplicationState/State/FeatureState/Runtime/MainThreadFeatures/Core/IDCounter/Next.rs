//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Next: Next

impl Legacy {

	/// Returns the current value and increments the counter.
	pub fn Next(&self) -> u64 {
		self.Value.fetch_add(1, AtomicOrdering::Relaxed)
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Legacy;
