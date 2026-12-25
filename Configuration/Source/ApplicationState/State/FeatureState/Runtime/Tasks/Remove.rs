//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Remove: Remove

impl Struct {
	/// Removes a run-ID from the registry (called on task.didEnd).
	pub fn Remove(&self, id:u64) {
		self.ActiveExecutions.remove(&id);

		dev_log!("task", "[TaskExecutionState] Execution removed id={}", id);
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::Struct,
	dev_log,
};
