//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::StoreTask: StoreTask

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {
	/// Stores a fetched or resolved task DTO under its run-ID.
	pub fn StoreTask(&self, id: u64, definition: Value) {
		let _ = self.TaskDefinitions.insert(id, definition);

		self.PruneTaskDefinitions();
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {
	/// Stores a fetched or resolved task DTO under its run-ID.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed `StoreTask`
	/// command to the task reactor and awaits the reply sent after the new
	/// snapshot is published. The actor applies the same bounded
	/// non-active-definition pruning as the default method.
	pub async fn StoreTask(&self, id: u64, definition: Value) {
		self.Reactor.StoreTask(id, definition).await;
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
