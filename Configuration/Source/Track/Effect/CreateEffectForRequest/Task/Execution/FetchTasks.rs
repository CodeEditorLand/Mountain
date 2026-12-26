//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::FetchTasks: task fetch flow
//!
//! ## Contract
//!
//! - `Fn(&Arc<RunTime>, Value) -> Result<Vec<Value>, String>`: sends the stored
//!   provider list with the filter to `ExtHostTaskService$fetchTasks` (5000
//!   ms), gives every returned task a stable `_id` (`task-<run-id>`) and stores
//!   it in `ApplicationState.Feature.Tasks.TaskDefinitions`.
//!
//! ## Limits
//!
//! - A provider failure is returned as an explicit error instead of silently
//!   becoming `[]`; does not validate the filter payload.

/// Fetches tasks from every registered provider through Cocoon and stores a
/// stable `task-<id>` for each returned task.
pub async fn Fn(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::Struct>,

	Filter:Value,
) -> Result<Vec<Value>, String> {

	let Providers =
		RunTime.Environment.ApplicationState.Feature.Tasks.Providers();

	match ProxyCocoon(
		RunTime,

		Target::Enum::ExtHostTaskService,

		"fetchTasks",

		json!([Filter, Providers]),

		5000,
	)
	.await
	{
		Ok(Reply) => {
			let RawTasks = match Reply {
				Value::Array(Items) => Items,

				Value::Object(Map) => {
					Map.get("tasks")
						.and_then(Value::as_array)
						.cloned()
						.unwrap_or_default()
				},

				_ => Vec::new(),
			};

			#[cfg(not(feature = "ReactorTasks"))]
			{
				Ok(RawTasks
					.iter()
					.map(|Task| {
						super::super::Registry::RegisterFetchedTask::Fn(
							RunTime, Task,
						)
					})
					.collect())
			}

			#[cfg(feature = "ReactorTasks")]
			{
				let mut Stored = Vec::with_capacity(RawTasks.len());

				for Task in &RawTasks {
					Stored.push(
						super::super::Registry::RegisterFetchedTask::Fn(
							RunTime, Task,
						)
						.await,
					);
				}

				Ok(Stored)
			}
		},

		Err(error) => {
			dev_log!(
				"ipc",

				"warn: [Task.Fetch] extension did not answer ({:?}); \
				 returning explicit error",
				error
			);

			Err(format!("Task.Fetch: {}", error))
		},
	}
}

use std::sync::Arc;

use Common::IPC::DTO::Target;

use serde_json::{Value, json};

use crate::{
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
	dev_log,
};
