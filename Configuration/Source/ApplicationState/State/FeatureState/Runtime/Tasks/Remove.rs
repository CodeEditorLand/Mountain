//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Remove: Remove

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Removes a run-ID from the registry (called on task.didEnd).
	pub fn Remove(&self, id:u64) {
		self.ActiveExecutions.remove(&id);

		dev_log!("task", "[TaskExecutionState] Execution removed id={}", id);
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Removes a run-ID from the registry (called on task.didEnd).
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed `Remove`
	/// command to the task reactor and awaits the reply sent after the new
	/// snapshot is published. Removing an absent run-ID is a no-op.
	pub async fn Remove(&self, id:u64) {
		self.Reactor.Remove(id).await;

		dev_log!("task", "[TaskExecutionState] Execution removed id={}", id);
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use serde_json::Value;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Tasks::RuntimeTasksRow,
	dev_log,
};
