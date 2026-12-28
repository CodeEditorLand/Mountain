//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Remove: Remove

impl Legacy {

	/// Removes and returns the value stored under `Key`.
	pub fn Remove(&self, Key:&str) -> Option<Value> {
		self.Entries.lock().remove(Key)
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
