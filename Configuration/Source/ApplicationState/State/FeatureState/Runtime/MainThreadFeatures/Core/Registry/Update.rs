//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Update: Update

impl Legacy {

	/// Applies `Change` to the value stored under `Key`; `false` when absent.
	pub fn Update<F>(&self, Key:&str, Change:F) -> bool
	where
		F: FnOnce(&mut Value), {
		let mut Guard = self.Entries.lock();

		match Guard.get_mut(Key) {
			Some(Entry) => {
				Change(Entry);

				true
			},

			None => false,
		}
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
