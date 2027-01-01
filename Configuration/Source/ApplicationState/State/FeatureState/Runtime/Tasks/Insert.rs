//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Insert: Insert

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {
	/// Inserts or replaces the stored definition for a run-ID.
	pub fn Insert(&self, id: u64, definition: Value) {
		let _ = self.ActiveExecutions.insert(id, definition);

		dev_log!("task", "[TaskExecutionState] Execution registered id={}", id);
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {
	/// Inserts or replaces the stored definition for a run-ID.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed `Insert`
	/// command to the task reactor and awaits the reply sent after the new
	/// snapshot is published.
	pub async fn Insert(&self, id: u64, definition: Value) {
		self.Reactor.Insert(id, definition).await;

		dev_log!("task", "[TaskExecutionState] Execution registered id={}", id);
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
