//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Clear: Clear

impl Legacy {

	/// Removes every entry.
	pub fn Clear(&self) { self.Entries.lock().clear(); }
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Legacy;
