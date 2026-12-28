//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Merge: Merge

impl Legacy {

	/// Inserts `Patch` when `Key` is absent; otherwise shallow-merges object
	/// fields into an object entry (or replaces a non-object entry).
	pub fn Merge(&self, Key:impl Into<String>, Patch:Value) -> Option<Value> {
		let Key = Key.into();

		let mut Guard = self.Entries.lock();

		match Guard.get_mut(&Key) {
			Some(Existing) => {
				if Existing.is_object() && Patch.is_object() {
					if let (Some(Target), Some(Source)) =
						(Existing.as_object_mut(), Patch.as_object())

					{
						for (Name, Value_) in Source {
							Target.insert(Name.clone(), Value_.clone());
						}
					}
				} else {
					*Existing = Patch;
				}

				Some(Existing.clone())
			},

			None => {
				Guard.insert(Key, Patch.clone());

				Some(Patch)
			},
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
