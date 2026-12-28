//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Append: Append

impl Legacy {

	/// Appends `Item` to the array stored under `Key`, creating the array when
	/// missing or non-array.
	pub fn Append(&self, Key:impl Into<String>, Item:Value) {
		let mut Guard = self.Entries.lock();

		let Slot =
			Guard.entry(Key.into()).or_insert_with(|| Value::Array(Vec::new()));

		if !Slot.is_array() {
			*Slot = Value::Array(Vec::new());
		}

		if let Some(Array) = Slot.as_array_mut() {
			Array.push(Item);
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
