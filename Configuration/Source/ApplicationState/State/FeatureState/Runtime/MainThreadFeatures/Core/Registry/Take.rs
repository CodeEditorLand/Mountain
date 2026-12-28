//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Take: Take

impl Legacy {

	/// Removes `Key` and returns the value that was stored under it.
	///
	/// Unlike `Get`, a successful `Take` leaves the registry without `Key`;
	/// taking an absent key returns `None` and leaves the registry unchanged.
	pub fn Take(&self, Key:&str) -> Option<Value> {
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
