//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::UpdateEntry: UpdateEntry

impl Legacy {

	/// Applies `Change` to the object stored under `Key`, coercing a missing
	/// or non-object entry to an empty object first; `false` when absent.
	pub fn UpdateEntry<F>(&self, Key:&str, Change:F) -> bool
	where
		F: FnOnce(&mut serde_json::Map<String, Value>), {
		let mut Guard = self.Entries.lock();

		match Guard.get_mut(Key) {
			Some(Entry) => {
				if !Entry.is_object() {
					*Entry = json!({});
				}

				match Entry.as_object_mut() {
					Some(Object) => {
						Change(Object);

						true
					},

					None => false,
				}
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
