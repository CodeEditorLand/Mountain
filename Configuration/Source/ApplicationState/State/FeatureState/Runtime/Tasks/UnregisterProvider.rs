//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::UnregisterProvider: UnregisterProvider

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Removes an extHost task provider handle.
	pub fn UnregisterProvider(&self, handle:u32) {
		self.TaskProviders.remove(&u64::from(handle));

		let _ = self.Registrations.Release_Task(u64::from(handle));

		dev_log!(
			"task",

			"[TaskExecutionState] Task provider unregistered handle={}",

			handle
		);
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Removes an extHost task provider handle.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed
	/// `UnregisterProvider` command to the task reactor and awaits the reply
	/// sent after the new snapshot is published. Removing an absent handle is
	/// a no-op.
	pub async fn UnregisterProvider(&self, handle:u32) {
		self.Reactor.UnregisterProvider(handle).await;

		let _ = self.Registrations.Release_Task(u64::from(handle));

		dev_log!(
			"task",

			"[TaskExecutionState] Task provider unregistered handle={}",

			handle
		);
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
