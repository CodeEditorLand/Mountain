//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugConsoles: GetAllDebugConsoles

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Returns every recorded debug console snapshot.
	pub fn GetAllDebugConsoles(&self) -> Vec<serde_json::Value> {
		self.DebugConsoles
			.range_cloned::<String, _>(..)
			.map(|(_, Entry)| Entry)
			.collect()
	}
}
