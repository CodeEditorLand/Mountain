//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Values: Values

impl Legacy {

	/// Returns clones of every stored value in key order.
	pub fn Values(&self) -> Vec<Value> {
		self.Entries.lock().values().cloned().collect()
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
