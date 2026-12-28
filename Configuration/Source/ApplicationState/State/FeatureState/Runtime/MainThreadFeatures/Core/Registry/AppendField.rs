//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::AppendField: AppendField

impl Legacy {

	/// Appends `Item` to the array field `Field` of the object stored under
	/// `Key`, creating the entry, object and array as needed.
	pub fn AppendField(&self, Key:&str, Field:&str, Item:Value) {
		let mut Guard = self.Entries.lock();

		let Entry = Guard.entry(Key.to_string()).or_insert_with(|| json!({}));

		if !Entry.is_object() {
			*Entry = json!({});
		}

		if let Some(Object) = Entry.as_object_mut() {
			let Slot = Object
				.entry(Field.to_string())
				.or_insert_with(|| Value::Array(Vec::new()));

			if !Slot.is_array() {
				*Slot = Value::Array(Vec::new());
			}

			if let Some(Array) = Slot.as_array_mut() {
				Array.push(Item);
			}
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
