//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Insert: Insert

impl Struct {
	/// Inserts or replaces the stored definition for a run-ID.
	pub fn Insert(&self, id:u64, definition:Value) {
		let _ = self.ActiveExecutions.insert(id, definition);

		dev_log!("task", "[TaskExecutionState] Execution registered id={}", id);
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
