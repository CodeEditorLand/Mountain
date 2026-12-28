//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Insert: Insert

impl Legacy {

	/// Stores `Entry` under `Key`, returning the replaced value.
	pub fn Insert(&self, Key:impl Into<String>, Entry:Value) -> Option<Value> {
		self.Entries.lock().insert(Key.into(), Entry)
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
