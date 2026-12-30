//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::CreateEffect: task effect constructor
//!
//! ## Contract
//!
//! - `Fn<R: Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for a matched task method and returns `None` otherwise.
//! - `MUST` keep the `Task.Fetch`/`Task.Execute`/`Task.Terminate` arms, the
//!   MainThread task arms (`createTaskId`, `customExecutionComplete`,
//!   `getTaskExecution`, `registerSupportedExecutions`, `registerTaskSystem`)
//!   and the inline tests in `Test`.
//!
//! ## Limits
//!
//! - Does not match or route IPC task wires; `Matches::Fn` and
//!   `RouteCommand::Fn` own those.

/// Builds the effect for a task method, or returns `None` when `MethodName`
/// is not matched.
///
/// The returned effect resolves to the proxied result or a fallback value.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"Task.Fetch" | "fetchTasks" => {
			effect!(run_time, {
				super::Execution::FetchTasks::Fn(
					&run_time,
					ValAt(&Parameters, 0),
				)
				.await
				.map(|Tasks| json!(Tasks))
			})
		},

		"Task.Execute" | "executeTask" => {
			effect!(run_time, {
				super::Execution::ExecuteTask::Fn(
					&run_time,
					ValAt(&Parameters, 0),
				)
				.await
			})
		},

		// Cocoon's `Tasks/Namespace.ts:104` sends `terminate_task` when an
		// extension calls `vscode.tasks.executeTask(...).terminate()` on
		// the returned TaskExecution. Forward to the extension host so the
		// task provider can stop the underlying process. A locally spawned
		// shell task is killed by pid first.
		"terminate_task" | "Task.Terminate" | "terminateTask" => {
			effect!(run_time, {
				super::Execution::TerminateTask::Fn(
					&run_time,
					ValAt(&Parameters, 0),
				)
				.await
			})
		},

		// MainThreadTaskShape.$createTaskId(task): mint a stable id for a task
		// DTO. The canonical signature keeps the same task on one id across
		// `$provideTasks` and a later `$executeTask`.
		"createTaskId" => {
			effect!(run_time, {
				let TaskDTO = ValAt(&Parameters, 0);

				let State =
					&run_time.Environment.ApplicationState.Feature.Tasks;

				let Signature = super::Registry::TaskSignature::Fn(&TaskDTO);

				#[cfg(not(feature = "ReactorTasks"))]
				let ID =
					State.TaskIDForSignature(&Signature).unwrap_or_else(|| {
						let ID = State.NextID();

						State.RememberTaskSignature(Signature.clone(), ID);

						ID
					});

				#[cfg(feature = "ReactorTasks")]
				let ID = match State.TaskIDForSignature(&Signature) {
					Some(ID) => ID,

					None => {
						let ID = State.NextID().await;

						State
							.RememberTaskSignature(Signature.clone(), ID)
							.await;

						ID
					},
				};

				Ok(json!(super::Commands::TaskEventID::Fn(ID)))
			})
		},

		// MainThreadTaskShape.$customExecutionComplete(id, result): record
		// the custom-execution result and report completion to Sky.
		"customExecutionComplete" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let RawID = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let ID = match &RawID {
					Value::String(Text) => Text.clone(),

					Value::Number(Number) => Number.to_string(),

					Value::Object(Map) => {
						Map.get("_id")
							.or_else(|| Map.get("id"))
							.or_else(|| Map.get("taskId"))
							.map(|Inner| {
								match Inner {
									Value::String(Text) => Text.clone(),

									Value::Number(Number) => Number.to_string(),

									_ => String::new(),
								}
							})
							.unwrap_or_default()
					},

					_ => String::new(),
				};

				let Result = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let ExitCode =
					Result.get("exitCode").and_then(Value::as_i64).unwrap_or(0);

				let TaskID = super::Commands::ExecutionID::Fn(&RawID);

				let ID = if ID.is_empty() {
					TaskID
						.map(super::Commands::TaskEventID::Fn)
						.unwrap_or_default()
				} else {
					ID
				};

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.CustomExecutions,
						Insert(
							ID.clone(),
							json!({
								"completedAt": Hosted::Time::Now_Millis::Fn(),
								"id": ID,
								"result": Result,
							}),
						)
					);

					if let Some(TaskID) = TaskID {
						#[cfg(not(feature = "ReactorTasks"))]
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Finish(TaskID, Some(ExitCode));

						#[cfg(feature = "ReactorTasks")]
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Tasks
							.Finish(TaskID, Some(ExitCode))
							.await;
					}

					let EventID = TaskID
						.map(super::Commands::TaskEventID::Fn)
						.unwrap_or_else(|| ID.clone());

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						"sky://task/completed",
						json!({
							"exitCode": ExitCode,
							"id": TaskID.unwrap_or(0),
							"name": "",
							"state": "ended",
							"taskId": EventID,
						}),
					);

					if let Some(TaskID) = TaskID {
						let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
							run_time.Environment.Require();

						let Prefix =
							Target::Enum::ExtHostTaskService.GetTargetPrefix();

						M!(IPCProvider
						.SendNotificationToSideCar(
							"cocoon-main".to_string(),

							format!("{}$onDidEndTaskProcess", Prefix),

							json!([{
								"exitCode": ExitCode,
								"id": super::Commands::TaskEventID::Fn(TaskID),
							}]),
						)
						.await |> Best_Effort(|Error| crate::dev_log!(
							"ipc",

							"warn: [SkyEmit] Cocoon notification failed: {:?}",

							Error
						)));

						M!(IPCProvider
						.SendNotificationToSideCar(
							"cocoon-main".to_string(),

							format!("{}$onDidEndTask", Prefix),

							json!([{ "id": super::Commands::TaskEventID::Fn(TaskID) }]),
						)
						.await |> Best_Effort(|Error| crate::dev_log!(
							"ipc",

							"warn: [SkyEmit] Cocoon notification failed: {:?}",

							Error
						)));
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:Task",
					),
				)
			})
		},

		// MainThreadTaskShape.$getTaskExecution(value): resolve the task
		// handle to the execution id Mountain recorded, returning the DTO
		// shape extHost expects (`{ id, task }`) or null when unknown.
		"getTaskExecution" => {
			effect!(run_time, {
				#[cfg(not(feature = "ReactorTasks"))]
				let Resolved = super::Commands::GetTaskExecution::Fn(
					&run_time,
					ValAt(&Parameters, 0),
				);

				#[cfg(feature = "ReactorTasks")]
				let Resolved = super::Commands::GetTaskExecution::Fn(
					&run_time,
					ValAt(&Parameters, 0),
				)
				.await;

				Ok(Resolved.unwrap_or(Value::Null))
			})
		},

		// MainThreadTaskShape.$registerSupportedExecutions(custom, shell,
		// process): record which execution kinds the extension host supports.
		"registerSupportedExecutions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.TaskSupportedExecutions,
					Insert(
						"flags".to_string(),
						json!({
							"custom": ValAt(&Parameters, 0),
							"process": ValAt(&Parameters, 2),
							"shell": ValAt(&Parameters, 1),
						}),
					)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:Task",
					),
				)
			})
		},

		// MainThreadTaskShape.$registerTaskSystem(key, info): store the task
		// system description keyed by its scheme.
		"registerTaskSystem" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Key = StringAt(&Parameters, 0);

				if !Key.is_empty() {
					crate::MainThreadWrite!(
						State.TaskSystems,
						Insert(Key, ValAt(&Parameters, 1))
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:Task",
					),
				)
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	/// A shell task with command + args becomes a quoted shell line.
	#[test]
	fn ParsesShellTask() {
		let Raw = json!({
			"definition": {
				"args": ["run", "build"],
				"command": "npm",
				"options": { "cwd": "/tmp/project" },
				"type": "shell",
			},
			"id": 7,
			"name": "build",
			"source": "workspace",
		});

		let Spec = ParseTask(&Raw, 1).expect("shell task must parse");

		assert_eq!(Spec.RunID, 7);

		assert_eq!(Spec.Name, "build");

		assert!(Spec.Shell);

		assert_eq!(Spec.CWD.as_deref(), Some("/tmp/project"));

		assert_eq!(ShellLine(&Spec), "npm run build");
	}

	/// A process execution keeps argv separate and does not use the shell.
	#[test]
	fn ParsesProcessTask() {
		let Raw = json!({
			"execution": {
				"args": ["--version"],
				"process": "node",
			},
			"name": "version",
			"source": { "label": "npm" },
		});

		let Spec = ParseTask(&Raw, 1).expect("process task must parse");

		assert!(!Spec.Shell);

		assert_eq!(Spec.Command, "node");

		assert_eq!(Spec.Args, vec!["--version".to_string()]);

		assert_eq!(Spec.Source, "npm");
	}

	/// A task with no command (custom execution / provider task) declines.
	#[test]
	fn DeclinesProviderTask() {
		assert!(
			ParseTask(
				&json!({ "definition": { "type": "npm" }, "name": "x" }),
				1
			)
			.is_none()
		);
	}

	/// Shell arguments with spaces and quotes are wrapped.
	#[test]
	fn QuotesShellArguments() {
		assert_eq!(QuoteArg("plain"), "plain");

		assert_eq!(QuoteArg("two words"), "\"two words\"");

		assert_eq!(QuoteArg("a\"b"), "\"a\\\"b\"");
	}

	/// Run ids are read from numbers, numeric strings and task objects.
	#[test]
	fn ReadsExecutionIDs() {
		assert_eq!(ExecutionID(&json!(42)), Some(42));

		assert_eq!(ExecutionID(&json!("42")), Some(42));

		assert_eq!(ExecutionID(&json!({ "task": { "id": 9 } })), Some(9));

		assert_eq!(ExecutionID(&json!({ "id": "x" })), None);
	}

	/// IPC task commands are claimed natively; other task wires stay on the
	/// Cocoon tier.
	#[test]
	fn ClaimsIPCTaskCommands() {
		assert!(HandlesCommand("tasks:executeTask"));

		assert!(HandlesCommand("tasks.executeTask"));

		assert!(HandlesCommand("tasks:fetchTasks"));

		assert!(HandlesCommand("tasks:taskExecutions"));

		assert!(HandlesCommand("tasks.registerTaskProvider"));

		assert!(!HandlesCommand("tasks:unknown"));

		assert!(!HandlesCommand("Task.Execute"));
	}

	/// Provider handles are read from numbers, numeric strings and objects.
	#[test]
	fn ReadsProviderHandles() {
		assert_eq!(ProviderHandleOf(&json!(7)), Some(7));

		assert_eq!(ProviderHandleOf(&json!("9")), Some(9));

		assert_eq!(ProviderHandleOf(&json!({ "handle": 11 })), Some(11));

		assert_eq!(ProviderHandleOf(&json!({ "handle": "12" })), Some(12));

		assert_eq!(ProviderHandleOf(&json!({ "handle": "x" })), None);
	}

	/// Problem matchers are read from the task DTO or its definition, including
	/// the singular `problemMatcher` spelling and a single non-array value.
	#[test]
	fn ParsesProblemMatchers() {
		let ArraySpec = ParseTask(
			&json!({
				"definition": { "command": "npm", "type": "shell" },
				"name": "build",
				"problemMatchers": ["$tsc", { "owner": "custom" }],
				"source": "workspace"
			}),
			1,
		)
		.expect("shell task must parse");

		assert_eq!(ArraySpec.ProblemMatchers.len(), 2);

		assert_eq!(ArraySpec.ProblemMatchers[0], json!("$tsc"));

		assert_eq!(ArraySpec.ProblemMatchers[1]["owner"], "custom");

		assert_eq!(
			ParseTask(
				&json!({
					"definition": {
						"command": "npm",
						"problemMatcher": "$eslint-stylish",
						"type": "shell"
					},
					"name": "lint",
					"source": "workspace"
				}),
				2,
			)
			.expect("shell task must parse")
			.ProblemMatchers,
			vec![json!("$eslint-stylish")]
		);

		assert!(
			ParseTask(
				&json!({
					"definition": { "command": "npm", "type": "shell" },
					"name": "plain",
					"source": "workspace"
				}),
				3,
			)
			.expect("shell task must parse")
			.ProblemMatchers
			.is_empty()
		);
	}

	use serde_json::json;

	use super::super::{
		Commands::{
			ExecutionID::Fn as ExecutionID,
			HandlesCommand::Fn as HandlesCommand,
			ProviderHandleOf::Fn as ProviderHandleOf,
		},
		Definition::{
			ParseTask::Fn as ParseTask,
			QuoteArg::Fn as QuoteArg,
			ShellLine::Fn as ShellLine,
		},
	};
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	IPC::{DTO::Target, Provider::Trait as _},
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{
		Text::StringAt::Fn as StringAt,
		Value::ValAt::Fn as ValAt,
	},
	MappedEffectType::MappedEffect::Type as MappedEffect,
};
