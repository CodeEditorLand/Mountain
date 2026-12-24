//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Remove: Remove

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;

impl Struct {
	/// Removes a run-ID from the registry (called on task.didEnd).
	pub fn Remove(&self, id:u64) {
		self.ActiveExecutions.remove(&id);

		dev_log!("task", "[TaskExecutionState] Execution removed id={}", id);
	}
}
