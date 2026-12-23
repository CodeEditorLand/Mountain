//! # LibraryMountain::Environment::TasksProvider: `Tasks::Trait` over task state
//!
//! ## Contract
//!
//! - Implements `Common::Tasks::Trait` for `MountainEnvironment` over
//!   `ApplicationState.Feature.Tasks` (`TaskProviders`, `TaskDefinitions`,
//!   `ActiveExecutions`, `TaskSignatures`).
//! - `RegisterTaskProvider(TaskType, ProviderHandle, SideCarIdentifier)` stores
//!   the extHost provider handle and task type in `TaskProviders`.
//! - `UnregisterTaskProvider(TaskType)` removes the handle registered for that
//!   type; an absent type is logged and acknowledged (idempotent).
//! - `FetchTasks(TaskType)` calls the shared `Task::FetchTasks` flow (Cocoon
//!   reverse `ExtHostTaskService$fetchTasks` → `ExtHostTask.$provideTasks`),
//!   assigns stable `task-<id>` ids and stores `TaskDefinitions`.
//! - `ExecuteTask(Task)` calls the shared `Task::ExecuteTask` flow: local
//!   shell/process spawn when a command exists, otherwise reverse `executeTask`
//!   with the provider list and run id; records `state: running`.
//! - `TerminateTask(TaskExecutionID)` calls the shared `Task::TerminateTask`
//!   flow: local pid kill first, otherwise reverse `terminateTask`; marks the
//!   execution `ended`.
//! - `GetTaskExecution(TaskExecutionID)` returns the stored execution as a
//!   `Tasks::DTO::TaskExecution` (id, task, pid, exitCode, isCompleted) or
//!   `Ok(None)` when the id is unknown/malformed.
//! - `GetTaskExecutions()` returns every non-ended execution as a
//!   `Tasks::DTO::TaskExecution` value.
//! - `OnDidStartTask`, `OnDidEndTask`, `OnDidStartTaskProcess` and
//!   `OnDidEndTaskProcess` subscribe the listener handle through
//!   `SubscriptionProvider` on `tasks.onDidStartTask`, `tasks.onDidEndTask`,
//!   `tasks.onDidStartTaskProcess` and `tasks.onDidEndTaskProcess`.
//! - Refuses a missing managed `ApplicationRunTime` or a reverse failure with
//!   `Error_Common::Enum::IPCError` (mechanism: `map_err` on the shared flow).
//!
//! ## Limits
//!
//! - `FetchTasks`/`ExecuteTask`/`TerminateTask` delegate to the Track task
//!   flow, so they inherit its reverse-call timeouts and its extension/custom
//!   task lifecycle limits (no awaited completion, terminalId 0).
//! - `GetTaskExecutions` filters `state == "ended"`. Ended entries remain in
//!   `ActiveExecutions` only for bounded retention: `Finish` evicts the oldest
//!   ended executions beyond `MaxRetainedExecutions` (256) together with their
//!   task definitions, while active executions are never evicted.
//! - `UnregisterTaskProvider` cannot remove a provider whose handle was not
//!   registered for that type; it logs and returns `Ok(())`.
//! - `SideCarIdentifier` is accepted by `RegisterTaskProvider` but only logged:
//!   `TaskExecutionState.TaskProviders` stores `{ handle, type }`, and the
//!   shared Track task flow (`Track/Effect/CreateEffectForRequest/Task.rs`)
//!   addresses `cocoon-main` for `executeTask`/`terminateTask` and the task
//!   callbacks. Cross-sidecar task routing needs the sidecar stored per
//!   provider and the shared flow to read it (recorded limit; this provider
//!   cannot route a task without changing that shared state and flow).
//! - Sky event emission stays in the shared Track task flow
//!   (`sky://task/completed` on end); this provider does not emit
//!   `sky://task/execute` or `sky://task/terminate` requests. Those two dead
//!   channels were removed from the `SkyEvent` table, the Sky listeners and the
//!   generated `SkyChannels.ts` catalog: their only emitters were the legacy
//!   typed gRPC handlers `RPC/CocoonService/Task/ExecuteTask.rs` and
//!   `RPC/CocoonService/Task/TerminateTask.rs`, which are unreachable because
//!   `Vine.proto`'s `CocoonService` exposes only the four generic RPCs and
//!   whose `//! ## Legacy` header excludes them from provenance. Task starts
//!   and stops travel through the shared Track task flow and the generic JSON
//!   IPC envelope, not through a typed RPC.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; task lifecycle events are emitted out-of-band by the shared Track
//!   task flow and generic Cocoon task notifications.

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	Tasks,
	Tasks::DTO::{
		Task as TaskDTO,
		TaskExecution,
		TaskPresentationOptions,
		TaskScope,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;

use super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task as TaskFlow,
	dev_log,
};

/// Builds the Common task DTO from a stored task definition/state entry.
fn TaskDtoOf(
	TaskValue:&Value,

	FallbackName:&str,

	FallbackType:&str,

	FallbackSource:&str,
) -> TaskDTO {
	let Definition =
		TaskValue.get("definition").cloned().unwrap_or(Value::Null);

	let Name = TaskValue
		.get("name")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.unwrap_or(FallbackName)
		.to_string();

	let Type = TaskValue
		.get("type")
		.and_then(Value::as_str)
		.map(str::to_string)
		.or_else(|| {
			Definition.get("type").and_then(Value::as_str).map(str::to_string)
		})
		.or_else(|| {
			if FallbackType.is_empty() {
				None
			} else {
				Some(FallbackType.to_string())
			}
		});

	let Source = match TaskValue.get("source") {
		Some(Value::String(Text)) => Some(Text.clone()),

		Some(Value::Object(Map)) => {
			Map.get("label").and_then(Value::as_str).map(str::to_string)
		},

		_ => {
			if FallbackSource.is_empty() {
				None
			} else {
				Some(FallbackSource.to_string())
			}
		},
	};

	let Execution = TaskValue.get("execution").cloned();

	let Presentation = TaskValue.get("presentation").cloned().and_then(|Raw| {
		serde_json::from_value::<TaskPresentationOptions>(Raw).ok()
	});

	let ProblemMatchers = TaskValue
		.get("problemMatchers")
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(|Item| Item.as_str().map(str::to_string))
				.collect()
		})
		.unwrap_or_default();

	let Detail =
		TaskValue.get("detail").and_then(Value::as_str).map(str::to_string);

	let IsBackground =
		TaskValue.get("isBackground").and_then(Value::as_bool).unwrap_or(false);

	let Scope =
		TaskValue.get("scope").and_then(Value::as_u64).and_then(|Raw| {
			match Raw {
				1 => Some(TaskScope::Global),

				2 => Some(TaskScope::Workspace),

				3 => Some(TaskScope::Folder),

				_ => None,
			}
		});

	TaskDTO {
		Definition,

		Detail,

		Execution,

		IsBackground,

		Name,

		Presentation,

		ProblemMatchers,

		Scope,

		Source,

		Type,
	}
}

/// Builds a `TaskExecution` DTO from one execution-state entry and its stored
/// task definition.
fn TaskExecutionDtoOf(
	ExecutionID:&str,

	Entry:&Value,

	TaskValue:Option<&Value>,
) -> TaskExecution {
	let ID = Entry
		.get("taskId")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| ExecutionID.to_string());

	let FallbackName =
		Entry.get("name").and_then(Value::as_str).unwrap_or("Task");

	let FallbackSource =
		Entry.get("source").and_then(Value::as_str).unwrap_or("");

	let Task = match TaskValue {
		Some(Stored) => TaskDtoOf(Stored, FallbackName, "", FallbackSource),

		None => {
			let Fallback = json!({
				"definition": Entry.get("definition").cloned().unwrap_or(Value::Null),
				"name": FallbackName,
				"source": FallbackSource,
			});

			TaskDtoOf(&Fallback, FallbackName, "", FallbackSource)
		},
	};

	let ProcessID =
		Entry.get("pid").and_then(Value::as_u64).map(|PID| PID as u32);

	let ExitCode =
		Entry.get("exitCode").and_then(Value::as_i64).map(|Code| Code as i32);

	let IsCompleted =
		Entry.get("state").and_then(Value::as_str) == Some("ended");

	TaskExecution { ExitCode, ID, IsCompleted, ProcessID, Task }
}

#[async_trait]
impl Tasks::Trait for MountainEnvironment {
	async fn RegisterTaskProvider(
		&self,

		TaskType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(ProviderHandle, &TaskType);

		dev_log!(
			"task",
			"[TasksProvider] Registered task provider type='{}' handle={} \
			 sidecar='{}'",
			TaskType,
			ProviderHandle,
			SideCarIdentifier
		);

		Ok(())
	}

	async fn UnregisterTaskProvider(
		&self,

		TaskType:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Tasks;

		match State.ProviderHandleForType(&TaskType) {
			Some(Handle) => State.UnregisterProvider(Handle),

			None => {
				dev_log!(
					"task",
					"warn: [TasksProvider] No task provider registered for \
					 type '{}'",
					TaskType
				);
			},
		}

		Ok(())
	}

	async fn FetchTasks(
		&self,

		TaskType:Option<String>,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let RunTime = self.RunTimeOf()?;

		let Filter = match TaskType {
			Some(Type) if !Type.is_empty() => json!({ "type": Type }),

			_ => Value::Null,
		};

		TaskFlow::FetchTasks(&RunTime, Filter)
			.await
			.map_err(|Description| Error_Common::Enum::IPCError { Description })
	}

	async fn ExecuteTask(
		&self,

		Task:Value,
	) -> Result<Value, Error_Common::Enum> {
		let RunTime = self.RunTimeOf()?;

		TaskFlow::ExecuteTask(&RunTime, Task)
			.await
			.map_err(|Description| Error_Common::Enum::IPCError { Description })
	}

	async fn TerminateTask(
		&self,

		TaskExecutionID:String,
	) -> Result<(), Error_Common::Enum> {
		let RunTime = self.RunTimeOf()?;

		TaskFlow::TerminateTask(&RunTime, json!(TaskExecutionID))
			.await
			.map(|_| ())
			.map_err(|Description| Error_Common::Enum::IPCError { Description })
	}

	async fn GetTaskExecutions(
		&self,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.Tasks;

		let mut Executions = Vec::new();

		for (ID, Entry) in State.ActiveExecutions.range_cloned::<u64, _>(..) {
			if Entry.get("state").and_then(Value::as_str) == Some("ended") {
				continue;
			}

			let TaskValue = State.GetTask(ID);

			let IdString = format!("task-{}", ID);

			let DTO = TaskExecutionDtoOf(&IdString, &Entry, TaskValue.as_ref());

			Executions.push(serde_json::to_value(DTO).unwrap_or(Value::Null));
		}

		Ok(Executions)
	}

	async fn GetTaskExecution(
		&self,

		TaskExecutionID:String,
	) -> Result<Option<TaskExecution>, Error_Common::Enum> {
		let Some(ID) = TaskFlow::ParseTaskID(&TaskExecutionID) else {
			return Ok(None);
		};

		let State = &self.ApplicationState.Feature.Tasks;

		let Some(Entry) = State.Get(ID) else {
			return Ok(None);
		};

		let TaskValue = State.GetTask(ID);

		Ok(Some(TaskExecutionDtoOf(
			&TaskExecutionID,
			&Entry,
			TaskValue.as_ref(),
		)))
	}

	async fn OnDidStartTask(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"tasks.onDidStartTask",

			ListenerHandle,
		);

		Ok(())
	}

	async fn OnDidEndTask(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"tasks.onDidEndTask",

			ListenerHandle,
		);

		Ok(())
	}

	async fn OnDidStartTaskProcess(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"tasks.onDidStartTaskProcess",

			ListenerHandle,
		);

		Ok(())
	}

	async fn OnDidEndTaskProcess(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"tasks.onDidEndTaskProcess",

			ListenerHandle,
		);

		Ok(())
	}
}

impl MountainEnvironment {
	/// Returns the managed runtime, or an explicit IPC error when Mountain has
	/// not attached one.
	fn RunTimeOf(&self) -> Result<Arc<ApplicationRunTime>, Error_Common::Enum> {
		self.ApplicationHandle
			.try_state::<Arc<ApplicationRunTime>>()
			.map(|State| State.inner().clone())
			.ok_or_else(|| {
				Error_Common::Enum::IPCError {
					Description:
						"TasksProvider: ApplicationRunTime is not managed"
							.to_string(),
				}
			})
	}
}
