//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Get: Get

impl Legacy {

	/// Returns a clone of the value stored under `Key`.
	pub fn Get(&self, Key:&str) -> Option<Value> {
		self.Entries.lock().get(Key).cloned()
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
