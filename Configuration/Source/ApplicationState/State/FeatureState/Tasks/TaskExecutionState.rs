//! # Mountain::ApplicationState::State::FeatureState::Tasks::TaskExecutionState
//!
//! ## What this is
//!
//! Active task execution registry keyed by a u64 run-ID from a monotonic
//! atomic counter: `NextID`, `Insert`, `Get` and `Remove`, storing the raw task
//! definition JSON so `tasks:getTaskExecution` can return it without asking
//! Cocoon again.
//!
//! ## What it refuses
//!
//! - Nothing at this level: unknown ids return `None`.

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::dev_log;

/// Registry of in-flight task executions.
#[derive(Clone)]
pub struct TaskExecutionState {
	/// Active executions: run-ID → task definition JSON.
	pub ActiveExecutions:Arc<BBTreeMap<u64, Value>>,

	/// Monotonic counter used to stamp each new execution.
	pub NextExecutionID:Arc<AtomicU64>,
}

impl Default for TaskExecutionState {
	fn default() -> Self {
		dev_log!(
			"task",
			"[TaskExecutionState] Initializing default task execution state..."
		);

		Self {
			ActiveExecutions:Arc::new(BBTreeMap::new()),

			NextExecutionID:Arc::new(AtomicU64::new(1)),
		}
	}
}

impl TaskExecutionState {
	/// Reserves the next unique run-ID (atomic fetch-add).
	pub fn NextID(&self) -> u64 {
		self.NextExecutionID.fetch_add(1, AtomicOrdering::Relaxed)
	}

	/// Inserts or replaces the stored definition for a run-ID.
	pub fn Insert(&self, id:u64, definition:Value) {
		let _ = self.ActiveExecutions.insert(id, definition);

		dev_log!("task", "[TaskExecutionState] Execution registered id={}", id);
	}

	/// Returns the stored definition for a run-ID, or `None` if not found.
	pub fn Get(&self, id:u64) -> Option<Value> {
		self.ActiveExecutions.read(&id, |_, Definition| Definition.clone())
	}

	/// Removes a run-ID from the registry (called on task.didEnd).
	pub fn Remove(&self, id:u64) {
		self.ActiveExecutions.remove(&id);

		dev_log!("task", "[TaskExecutionState] Execution removed id={}", id);
	}
}
