//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::TerminateTask: task termination flow
//!
//! ## Contract
//!
//! - `Fn(&Arc<RunTime>, Value) -> Result<Value, String>`: terminates a task:
//!   local pid tasks are killed directly and answer `{ id, terminated: true }`;
//!   a kill failure is logged and returned as an explicit `Err` (the execution
//!   stays `running` and its pid stays in the running-task map so a later
//!   terminate can retry); every other execution is forwarded to Cocoon's
//!   reverse `terminateTask` (5000 ms) and marked `ended`.
//! - `OutcomeOf(u64, u32, Result<(), String>) -> Result<Value, String>`: pure
//!   mapping of a local kill result to `{ id, taskId, terminated: true }` or
//!   the explicit failure error.
//!
//! ## Limits
//!
//! - Does not validate the execution payload; a non-local execution with no
//!   provider is refused by Cocoon with an explicit error.
//! - Does not wait for the process to exit or emit the end notifications
//!   itself; the spawn monitor does that when the killed process exits.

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
			.and_then(|Map| Map.get(&TaskID).copied());

		if let Some(PID) = PID {
			match super::KillProcess::Fn(PID).await {
				Ok(()) => {
					if let Ok(mut Map) = super::RunningTaskMap::Fn().lock() {
						let _ = Map.remove(&TaskID);
					}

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

					return OutcomeOf(TaskID, PID, Ok(()));
				},

				Err(Error) => {
					dev_log!(
						"task",

						"warn: [Task.Terminate] failed to kill local task \
						 id={} pid={}: {}; leaving execution running",
						TaskID,

						PID,

						Error
					);

					return OutcomeOf(TaskID, PID, Err(Error));
				},
			}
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

/// Maps a local kill result to the terminate reply or an explicit failure.
pub(super) fn OutcomeOf(
	TaskID:u64,

	PID:u32,

	KillResult:Result<(), String>,
) -> Result<Value, String> {

	match KillResult {
		Ok(()) => {
			Ok(json!({
				"id": TaskID,
				"taskId": super::super::Commands::TaskEventID::Fn(TaskID),
				"terminated": true,
			}))
		},

		Err(Error) => {
			Err(format!(
				"Task.Terminate: failed to kill local task id={} pid={}: {}",

				TaskID, PID, Error
			))
		},
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::OutcomeOf;

	/// A successful kill answers `{ id, taskId, terminated: true }`.
	#[test]
	fn SuccessfulKillReportsTerminated() {
		let Reply = OutcomeOf(7, 42, Ok(())).expect("kill success must reply");

		assert_eq!(Reply["id"], json!(7));

		assert_eq!(Reply["taskId"], "task-7");

		assert_eq!(Reply["terminated"], json!(true));
	}

	/// A kill failure is reported as an explicit error, never
	/// `terminated: true`.
	#[test]
	fn FailedKillReportsExplicitError() {
		let Error = OutcomeOf(
			7,

			42,

			Err("Task.KillProcess: killer exited with code Some(1) for pid=42"
				.to_string()),
		)
		.expect_err("kill failure must be an error");

		assert!(
			Error.contains("failed to kill"),

			"unexpected error: {}",

			Error
		);

		assert!(Error.contains("id=7"), "unexpected error: {}", Error);

		assert!(Error.contains("pid=42"), "unexpected error: {}", Error);
	}
}

use std::sync::Arc;

use Common::IPC::DTO::Target;

use serde_json::{Value, json};

use crate::{
	Track::Effect::CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
	dev_log,
};
