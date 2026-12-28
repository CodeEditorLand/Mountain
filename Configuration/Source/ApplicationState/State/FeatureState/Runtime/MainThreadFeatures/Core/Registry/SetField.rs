//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::SetField: SetField

impl Legacy {

	/// Sets the field `Field` of the object stored under `Key`; `false` when
	/// `Key` is absent.
	pub fn SetField(&self, Key:&str, Field:&str, FieldValue:Value) -> bool {
		self.UpdateEntry(Key, |Object| {
			Object.insert(Field.to_string(), FieldValue);
		})
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
