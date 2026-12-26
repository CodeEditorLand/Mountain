//! # LibraryMountain::Environment::Runtime::TasksProvider::DTO::TaskExecutionDTOOf: leaf

/// Builds a `TaskExecution` DTO from one execution-state entry and its stored
/// task definition.
pub(crate) fn Fn(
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
		Some(Stored) => TaskDTOOf(Stored, FallbackName, "", FallbackSource),

		None => {
			let Fallback = json!({
				"definition": Entry.get("definition").cloned().unwrap_or(Value::Null),
				"name": FallbackName,
				"source": FallbackSource,
			});

			TaskDTOOf(&Fallback, FallbackName, "", FallbackSource)
		},
	};

	let ProcessID =
		Entry.get("pid").and_then(Value::as_u64).map(|PID| PID as u32);

	TaskExecution {
		ExitCode:Entry
			.get("exitCode")
			.and_then(Value::as_i64)
			.map(|Code| Code as i32),

		ID,

		IsCompleted:Entry.get("state").and_then(Value::as_str) == Some("ended"),

		ProcessID,

		Task,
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

use super::{
	super::super::super::MountainEnvironment::MountainEnvironment,
	TaskDTOOf::Fn as TaskDTOOf,
};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task as TaskFlow,
	dev_log,
};
