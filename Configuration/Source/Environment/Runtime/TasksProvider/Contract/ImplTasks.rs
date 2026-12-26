//! # LibraryMountain::Environment::Runtime::TasksProvider::Contract::ImplTasks: leaf

#[async_trait]
impl Tasks::Trait for MountainEnvironment {

	async fn RegisterTaskProvider(
		&self,

		TaskType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		#[cfg(not(feature = "ReactorTasks"))]
		self.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(ProviderHandle, &TaskType);

		#[cfg(feature = "ReactorTasks")]
		self.ApplicationState
			.Feature
			.Tasks
			.RegisterProvider(ProviderHandle, &TaskType)
			.await;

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
			Some(Handle) => {
				#[cfg(not(feature = "ReactorTasks"))]
				State.UnregisterProvider(Handle);

				#[cfg(feature = "ReactorTasks")]
				State.UnregisterProvider(Handle).await;
			},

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

		let mut Collect = |ID:u64, Entry:Value, Task:Option<Value>| {
			if Entry.get("state").and_then(Value::as_str) == Some("ended") {
				return;
			}

			let IDString = format!("task-{}", ID);

			Executions.push(
				serde_json::to_value(TaskExecutionDTOOf(
					&IDString,

					&Entry,

					Task.as_ref(),
				))
				.unwrap_or(Value::Null),
			);
		};

		#[cfg(not(feature = "ReactorTasks"))]
		for (ID, Entry) in State.ActiveExecutions.range_cloned::<u64, _>(..) {
			let Task = State.GetTask(ID);

			Collect(ID, Entry, Task);
		}

		#[cfg(feature = "ReactorTasks")]
		State.Reactor.Read(|Snapshot| {
			for (ID, Entry) in
				Snapshot.ActiveExecutions.range_cloned::<u64, _>(..)

			{
				let Task = Snapshot
					.TaskDefinitions
					.read(&ID, |_, Definition| Definition.clone());

				Collect(ID, Entry, Task);
			}
		});

		drop(Collect);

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

		Ok(Some(TaskExecutionDTOOf(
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
	DTO::TaskExecutionDTOOf::Fn as TaskExecutionDTOOf,
};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task as TaskFlow,
	dev_log,
};
