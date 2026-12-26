//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::TerminateTask: task termination flow
//!
//! ## Contract
//!
//! - `Fn(&Arc<RunTime>, Value) -> Result<Value, String>`: terminates a task:
//!   local pid tasks are killed directly and answer `{ id, terminated: true }`;
//!   every other execution is forwarded to Cocoon's reverse `terminateTask`
//!   (5000 ms) and marked `ended`.
//!
//! ## Limits
//!
//! - Does not validate the execution payload; a non-local execution with no
//!   provider is refused by Cocoon with an explicit error.

/// Terminates a task: local pid tasks are killed directly, every other
/// execution is forwarded to Cocoon's reverse `terminateTask`.
pub async fn Fn(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::Struct>,

	Execution:Value,
) -> Result<Value, String> {

	if let Some(TaskID) = super::super::Commands::ExecutionID::Fn(&Execution) {
		let PID = super::RunningTaskMap::Fn()
			.lock()
			.ok()
			.and_then(|mut Map| Map.remove(&TaskID));

		if let Some(PID) = PID {
			super::KillProcess::Fn(PID).await;

			#[cfg(not(feature = "ReactorTasks"))]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.Finish(TaskID, None);

			#[cfg(feature = "ReactorTasks")]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.Finish(TaskID, None)
				.await;

			dev_log!(
				"task",

				"[Task.Terminate] killed local task id={} pid={}",

				TaskID,

				PID
			);

			return Ok(json!({
				"id": TaskID,
				"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
				"terminated": true,
			}));
		}
	}

	let Providers =
		RunTime.Environment.ApplicationState.Feature.Tasks.Providers();

	let TaskID = super::super::Commands::ExecutionID::Fn(&Execution);

	let Payload = json!([
		(match TaskID {
		Some(ID) => {
			json!({
				"id": super::super::Commands::TaskEventID::Fn(ID),
				"task": Execution.clone(),
			})
		},

		None => Execution.clone(),
	}),

		{
			"providers": Providers,
			"startId": TaskID.map(super::super::Commands::TaskEventID::Fn),
		}
	]);

	match ProxyCocoon(
		RunTime,

		Target::Enum::ExtHostTaskService,

		"terminateTask",

		Payload,

		5000,
	)
	.await
	{
		Ok(Reply) => {
			if let Some(TaskID) = TaskID {
				#[cfg(not(feature = "ReactorTasks"))]
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.Finish(TaskID, None);

				#[cfg(feature = "ReactorTasks")]
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Tasks
					.Finish(TaskID, None)
					.await;
			}

			Ok(Reply)
		},

		Err(error) => {
			dev_log!(
				"ipc",

				"warn: [Task.Terminate] extension did not answer ({:?}); \
				 returning explicit error",
				error
			);

			Err(format!("Task.Terminate: {}", error))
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
