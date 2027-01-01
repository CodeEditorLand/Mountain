//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::GetTask: GetTask

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Returns the stored task DTO for a run-ID.
	pub fn GetTask(&self, id:u64) -> Option<Value> {
		self.TaskDefinitions.read(&id, |_, Definition| Definition.clone())
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Returns the stored task DTO for a run-ID.
	///
	/// # Reactor mode
	///
	/// Borrows the latest immutable snapshot synchronously with no mutex.
	pub fn GetTask(&self, id:u64) -> Option<Value> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.TaskDefinitions
				.read(&id, |_, Definition| Definition.clone())
		})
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
