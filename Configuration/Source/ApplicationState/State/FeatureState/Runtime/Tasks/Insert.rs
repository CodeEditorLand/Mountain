//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Insert: Insert

impl Struct {
	/// Inserts or replaces the stored definition for a run-ID.
	pub fn Insert(&self, id:u64, definition:Value) {
		let _ = self.ActiveExecutions.insert(id, definition);

		dev_log!("task", "[TaskExecutionState] Execution registered id={}", id);
	}
}

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Tasks::Struct;
