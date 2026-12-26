//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Finish: Finish

#[cfg(not(feature = "ReactorTasks"))]
impl Struct {

	/// Marks an execution as ended while keeping its state readable.
	pub fn Finish(&self, id:u64, exit_code:Option<i64>) {
		let EndedAt = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Duration| Duration.as_millis() as u64)
			.unwrap_or(0);

		let Changed = self
			.ActiveExecutions
			.update(&id, |_, Entry| {
				if !Entry.is_object() {
					*Entry = serde_json::json!({});
				}

				if let Some(Object) = Entry.as_object_mut() {
					Object.insert(
						"state".to_string(),

						serde_json::json!("ended"),
					);

					Object.insert(
						"endedAt".to_string(),

						serde_json::json!(EndedAt),
					);

					if let Some(Code) = exit_code {
						Object.insert(
							"exitCode".to_string(),

							serde_json::json!(Code),
						);
					}
				}
			})
			.is_some();

		if !Changed {
			let _ = self.ActiveExecutions.insert(
				id,

				serde_json::json!({
					"endedAt": EndedAt,
					"exitCode": exit_code,
					"id": id,
					"state": "ended",
				}),
			);
		}

		dev_log!(
			"task",

			"[TaskExecutionState] Execution finished id={} exitCode={:?}",

			id,

			exit_code
		);

		self.PruneEndedExecutions();
	}
}

#[cfg(feature = "ReactorTasks")]
impl Struct {

	/// Marks an execution as ended while keeping its state readable.
	///
	/// # Reactor mode
	///
	/// Under `ReactorTasks` this is an `async fn`: it sends a typed `Finish`
	/// command to the task reactor and awaits the reply sent after the new
	/// snapshot is published. The actor applies the same update-or-insert
	/// shape and the same bounded ended-execution pruning as the default
	/// method, then publishes the execution and definition maps together.
	pub async fn Finish(&self, id:u64, exit_code:Option<i64>) {
		self.Reactor.Finish(id, exit_code).await;

		dev_log!(
			"task",

			"[TaskExecutionState] Execution finished id={} exitCode={:?}",

			id,

			exit_code
		);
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
