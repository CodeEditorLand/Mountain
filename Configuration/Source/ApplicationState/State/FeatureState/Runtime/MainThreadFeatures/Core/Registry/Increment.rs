//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Increment: Increment

impl Legacy {

	/// Increments the numeric value stored under `Key` by one (starting at
	/// zero when missing or non-numeric) and returns the new value.
	pub fn Increment(&self, Key:impl Into<String>) -> u64 {
		let mut Guard = self.Entries.lock();

		let Entry = Guard.entry(Key.into()).or_insert_with(|| json!(0));

		let Current = Entry.as_u64().unwrap_or(0).saturating_add(1);

		*Entry = json!(Current);

		Current
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
