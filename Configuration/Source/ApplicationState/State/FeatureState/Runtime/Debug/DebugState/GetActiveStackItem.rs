//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetActiveStackItem: GetActiveStackItem

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Returns the focused stack item, if one is recorded.
	pub fn GetActiveStackItem(&self) -> Option<serde_json::Value> {
		self.ActiveStackItem.lock().clone()
	}
}
