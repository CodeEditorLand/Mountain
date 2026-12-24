//! # LibraryMountain::Environment::Runtime::TasksProvider::Dto::TaskDtoOf: leaf

/// Builds the Common task DTO from a stored task definition/state entry.
pub(crate) fn Fn(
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

use std::sync::Arc;
use Common::{
	Error::Common as Error_Common,
	Tasks,
	Tasks::DTO::Execution::Task::Struct as TaskDTO,
	Tasks::DTO::Execution::TaskExecution::Struct as TaskExecution,
	Tasks::DTO::Option::TaskPresentationOptions::Struct as TaskPresentationOptions,
	Tasks::DTO::Option::TaskScope::Enum as TaskScope,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Manager;
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	Track::Effect::CreateEffectForRequest::Task as TaskFlow,
	dev_log,
};
