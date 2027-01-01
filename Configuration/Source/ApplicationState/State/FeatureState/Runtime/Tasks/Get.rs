//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Get: Get

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {
	/// Returns the stored definition for a run-ID, or `None` if not found.
	pub fn Get(&self, id: u64) -> Option<Value> {
		self.ActiveExecutions.read(&id, |_, Definition| Definition.clone())
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {
	/// Returns the stored definition for a run-ID, or `None` if not found.
	///
	/// # Reactor mode
	///
	/// Borrows the latest immutable snapshot synchronously with no mutex.
	pub fn Get(&self, id: u64) -> Option<Value> {
		self.Reactor.Read(|Snapshot| {
			Snapshot
				.ActiveExecutions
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
