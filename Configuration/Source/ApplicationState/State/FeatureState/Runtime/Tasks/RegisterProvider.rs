//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::RegisterProvider: RegisterProvider

#[cfg(not(feature = "ReactorTasks"))]
impl RuntimeTasksRow {

	/// Registers an extHost task provider handle and its task type.
	pub fn RegisterProvider(&self, handle:u32, task_type:&str) {
		let _ = self.Registrations.Release_Task(u64::from(handle));

		if let Err(Refusal) =
			self.Registrations.Replace_Task(u64::from(handle), task_type)

		{
			dev_log!(
				"task",

				"[TaskExecutionState] Task provider registration refused: {}",

				Refusal.Message
			);

			return;
		}

		let _ = self.TaskProviders.insert(
			u64::from(handle),

			serde_json::json!({
				"handle": handle,
				"type": task_type,
			}),
		);

		dev_log!(
			"task",

			"[TaskExecutionState] Task provider registered handle={} type={}",

			handle,

			task_type
		);
	}
}

#[cfg(feature = "ReactorTasks")]
impl RuntimeTasksRow {

	/// Registers an extHost task provider handle and its task type.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed
	/// `RegisterProvider` command to the task reactor and awaits the reply
	/// sent after the new snapshot is published.
	pub async fn RegisterProvider(&self, handle:u32, task_type:&str) {
		let _ = self.Registrations.Release_Task(u64::from(handle));

		if let Err(Refusal) =
			self.Registrations.Replace_Task(u64::from(handle), task_type)

		{
			dev_log!(
				"task",

				"[TaskExecutionState] Task provider registration refused: {}",

				Refusal.Message
			);

			return;
		}

		self.Reactor.RegisterProvider(handle, task_type).await;

		dev_log!(
			"task",

			"[TaskExecutionState] Task provider registered handle={} type={}",

			handle,

			task_type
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
