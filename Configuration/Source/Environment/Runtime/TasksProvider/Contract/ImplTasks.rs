//! # LibraryMountain::Environment::Runtime::TasksProvider::Contract::ImplTasks: leaf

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

		TaskFlow::Execution::FetchTasks::Fn(&RunTime, Filter)
			.await
			.map_err(|Description| Error_Common::Enum::IPCError { Description })
	}

	async fn ExecuteTask(
		&self,

		Task:Value,
	) -> Result<Value, Error_Common::Enum> {
		TaskFlow::Execution::ExecuteTask::Fn(&self.RunTimeOf()?, Task)
			.await
			.map_err(|Description| Error_Common::Enum::IPCError { Description })
	}

	async fn TerminateTask(
		&self,

		TaskExecutionID:String,
	) -> Result<(), Error_Common::Enum> {
		TaskFlow::Execution::TerminateTask::Fn(
			&self.RunTimeOf()?,
			json!(TaskExecutionID),
		)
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

			let IdString = format!("task-{}", ID);

			Executions.push(
				serde_json::to_value(TaskExecutionDtoOf(
					&IdString,
					&Entry,
					State.GetTask(ID).as_ref(),
				))
				.unwrap_or(Value::Null),
			);
		}

		Ok(Executions)
	}

	async fn GetTaskExecution(
		&self,

		TaskExecutionID:String,
	) -> Result<Option<TaskExecution>, Error_Common::Enum> {
		let Some(ID) = TaskFlow::Commands::ParseTaskID::Fn(&TaskExecutionID)
		else {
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
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"tasks.onDidStartTask",

			ListenerHandle,
		);

		Ok(())
	}

	async fn OnDidEndTask(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"tasks.onDidEndTask",

			ListenerHandle,
		);

		Ok(())
	}

	async fn OnDidStartTaskProcess(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"tasks.onDidStartTaskProcess",

			ListenerHandle,
		);

		Ok(())
	}

	async fn OnDidEndTaskProcess(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"tasks.onDidEndTaskProcess",

			ListenerHandle,
		);

		Ok(())
	}
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	Tasks,
	Tasks::DTO::{
		Execution::{
			Task::Struct as TaskDTO,
			TaskExecution::Struct as TaskExecution,
		},
		Option::{
			TaskPresentationOptions::Struct as TaskPresentationOptions,
			TaskScope::Enum as TaskScope,
		},
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Dto::TaskExecutionDtoOf::Fn as TaskExecutionDtoOf,
};
use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task as TaskFlow,
	dev_log,
};
