//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::RouteCommand: native IPC task command router
//!
//! ## Contract
//!
//! - `Fn(&Arc<RunTime>, &str, &[Value]) -> Option<Result<Value, String>>`:
//!   routes the native IPC task commands (`tasks:executeTask`/
//!   `tasks.executeTask`, `tasks:fetchTasks`/`tasks.getTasks`,
//!   `tasks:taskExecutions`, `tasks:getTaskExecution` and the Grove
//!   `tasks.registerTaskProvider`/`tasks.unregisterTaskProvider` notifications)
//!   through the shared task flow; an unclaimed wire returns `None` so the
//!   caller can relay it to Cocoon.
//!
//! ## Limits
//!
//! - The remaining `tasks:*` wires stay on the Cocoon tier; only the wires
//!   listed in the contract are claimed here.

/// Routes one IPC task command (`tasks:*` or Grove's `tasks.*`) through the
/// shared task flow, returning `None` for a command this domain does not own.
pub async fn Fn(
	RunTime:&Arc<crate::RunTime::ApplicationRunTime::Struct>,

	MethodName:&str,

	Arguments:&[Value],
) -> Option<Result<Value, String>> {

	match MethodName {
		"tasks:executeTask" | "tasks.executeTask" => {
			let Raw = Arguments.first().cloned().unwrap_or(Value::Null);

			let Task = Raw
				.get("task")
				.filter(|Inner| Inner.is_object())
				.cloned()
				.unwrap_or(Raw);

			Some(super::Execution::ExecuteTask::Fn(RunTime, Task).await)
		},

		"tasks:fetchTasks" | "tasks.fetchTasks" | "tasks:getTasks"
		| "tasks.getTasks" => {
			let Raw = Arguments.first().cloned().unwrap_or(Value::Null);

			let Filter = Raw.get("filter").cloned().unwrap_or(Raw);

			Some(
				super::Execution::FetchTasks::Fn(RunTime, Filter)
					.await
					.map(|Tasks| json!(Tasks)),
			)
		},

		"tasks:taskExecutions" | "tasks.taskExecutions" => {
			Some(
				RunTime
					.Environment
					.GetTaskExecutions()
					.await
					.map(|Executions| json!(Executions))
					.map_err(|Error| format!("{}: {:?}", MethodName, Error)),
			)
		},

		"tasks:getTaskExecution" | "tasks.getTaskExecution" => {
			let Raw = Arguments.first().cloned().unwrap_or(Value::Null);

			let Stored =
				super::Commands::ExecutionID::Fn(&Raw).and_then(|ID| {
					RunTime.Environment.ApplicationState.Feature.Tasks.Get(ID)
				});

			Some(Ok(Stored.unwrap_or(Value::Null)))
		},

		"tasks.registerTaskProvider" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Handle = Payload
				.get("handle")
				.and_then(super::Commands::ProviderHandleOf::Fn)
				.or_else(|| {
					Arguments
						.first()
						.and_then(super::Commands::ProviderHandleOf::Fn)
				});

			let Some(Handle) = Handle else {
				return Some(Err(
					"tasks.registerTaskProvider: missing handle".to_string()
				));
			};

			let TaskType = Payload
				.get("type")
				.and_then(Value::as_str)
				.or_else(|| Arguments.get(1).and_then(Value::as_str))
				.unwrap_or("")
				.to_string();

			let Sidecar = Payload
				.get("extension_id")
				.and_then(Value::as_str)
				.unwrap_or("cocoon-main")
				.to_string();

			Some(
				RunTime
					.Environment
					.RegisterTaskProvider(TaskType, Handle, Sidecar)
					.await
					.map(|_| json!(null))
					.map_err(|Error| format!("{}: {:?}", MethodName, Error)),
			)
		},

		"tasks.unregisterTaskProvider" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Handle = Payload
				.get("handle")
				.and_then(super::Commands::ProviderHandleOf::Fn)
				.or_else(|| {
					Arguments
						.first()
						.and_then(super::Commands::ProviderHandleOf::Fn)
				});

			let Some(Handle) = Handle else {
				return Some(Err(
					"tasks.unregisterTaskProvider: missing handle".to_string(),
				));
			};

			#[cfg(not(feature = "ReactorTasks"))]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.UnregisterProvider(Handle);

			#[cfg(feature = "ReactorTasks")]
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.Tasks
				.UnregisterProvider(Handle)
				.await;

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"Task:UnregisterProvider",
				),
			))
		},

		"tasks.unregisterEvent" => {
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"Task:UnregisterEvent",
				),
			))
		},

		_ => None,
	}
}

use std::sync::Arc;

use Common::Tasks::Trait as _;

use serde_json::{Value, json};
