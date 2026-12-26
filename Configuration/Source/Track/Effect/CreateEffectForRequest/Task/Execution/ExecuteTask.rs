//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::ExecuteTask: task execution flow
//!
//! ## Contract
//!
//! - `Fn(&Arc<RunTime>, Value) -> Result<Value, String>`: resolves and executes
//!   one task: local shell/process tasks spawn directly, provider/custom tasks
//!   go through Cocoon's reverse `executeTask`.
//! - Sends a non-locally-spawnable task with its run id and the stored provider
//!   list to `ExtHostTaskService$executeTask` (30000 ms) and records the
//!   execution as `running` in `ApplicationState.Feature.Tasks`.
//!
//! ## Limits
//!
//! - Refuses a task whose handle cannot be resolved and a provider task with no
//!   local command and no provider with an explicit error.
//! - Does not validate the task payload.

/// Resolves and executes one task: local shell/process tasks spawn directly,
/// provider/custom tasks go through Cocoon's reverse `executeTask`.
pub async fn Fn(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::Struct>,

	RawTask:Value,
) -> Result<Value, String> {

	let Some(mut TaskValue) =
		super::super::Registry::ResolveTaskDTO::Fn(RunTime, &RawTask)

	else {
		return Err(
			"Task.Execute: task handle could not be resolved to a stored \
			 definition"
				.to_string(),
		);
	};

	#[cfg(not(feature = "ReactorTasks"))]
	let TaskID =
		super::super::Registry::EnsureTaskID::Fn(RunTime, &mut TaskValue);

	#[cfg(feature = "ReactorTasks")]
	let TaskID =
		super::super::Registry::EnsureTaskID::Fn(RunTime, &mut TaskValue).await;

	let TaskType = super::super::Definition::TaskTypeName::Fn(&TaskValue);

	let HasProvider = !TaskType.is_empty()

		&& RunTime
			.Environment
			.ApplicationState
			.Feature
			.Tasks
			.ProviderHandleForType(&TaskType)
			.is_some();

	if let Some(Spec) =
		super::super::Definition::ParseTask::Fn(&TaskValue, TaskID)

	{
		match super::SpawnLocalTask::Fn(RunTime, Spec).await {
			Ok(Value) => return Ok(Value),

			Err(Error) => {
				dev_log!(
					"task",

					"warn: [Task.Execute] local spawn failed ({}); provider={}",

					Error,

					HasProvider
				);

				if !HasProvider {
					return Err(format!("Task.Execute: {}", Error));
				}
			},
		}
	}

	let Providers =
		RunTime.Environment.ApplicationState.Feature.Tasks.Providers();

	let TaskName = TaskValue
		.get("name")
		.and_then(Value::as_str)
		.unwrap_or("Task")
		.to_string();

	let TaskSource =
		super::super::Definition::SourceLabel::Fn(TaskValue.get("source"));

	let Payload = json!([
		TaskValue.clone(),

		{
			"name": TaskName.clone(),
			"providers": Providers,
			"runId": TaskID,
			"source": TaskSource.clone(),
			"startId": super::super::Commands::TaskEventID::Fn(TaskID),
		}
	]);

	match ProxyCocoon(
		RunTime,

		Target::Enum::ExtHostTaskService,

		"executeTask",

		Payload,

		30000,
	)
	.await
	{
		Ok(Reply) => {
			let Entry = json!({
				"definition": TaskValue
					.get("definition")
					.cloned()
					.unwrap_or_else(|| json!({})),
				"id": TaskID,
				"name": TaskName,
				"source": TaskSource,
				"startedAt": std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|Duration| Duration.as_millis() as u64)
					.unwrap_or(0),
				"state": "running",
				"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
			});

			#[cfg(not(feature = "ReactorTasks"))]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.Insert(TaskID, Entry);

			#[cfg(feature = "ReactorTasks")]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.Insert(TaskID, Entry)
				.await;

			Ok(Reply)
		},

		Err(error) => {
			dev_log!(
				"ipc",

				"warn: [Task.Execute] extension did not answer ({:?}); \
				 returning explicit error",
				error
			);

			Err(format!("Task.Execute: {}", error))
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
