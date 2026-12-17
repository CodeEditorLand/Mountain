//! # Mountain::RPC::CocoonService::Task::ExecuteTask
//!
//! ## What this is
//!
//! Forwards a task-execution request to Sky over `sky://task/execute`:
//! allocates a run-ID from the task registry, stores the task definition JSON
//! for `tasks:getTaskExecution`, emits the event and returns the real id.
//!
//! ## What it refuses
//!
//! - Emission failure: `Status::internal` with `"task.execute: …"`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{ExecuteTaskRequest, ExecuteTaskResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ExecuteTaskRequest,
) -> Result<Response<ExecuteTaskResponse>, Status> {
	// Allocate a stable run-ID from the execution registry.
	let TaskID = Service.environment.ApplicationState.Feature.Tasks.NextID();

	dev_log!(
		"task",
		"[CocoonService] execute_task: id={} name={} source={}",
		TaskID,
		Request.name,
		Request.source
	);

	// Build the task definition to keep in the registry.
	let Definition = match Request.definition {
		Some(ref Def) => {
			json!({
				"id":     TaskID,
				"name":   Request.name,
				"source": Request.source,
				"type":   Def.r#type,
			})
		},

		None => {
			json!({
				"id":     TaskID,
				"name":   Request.name,
				"source": Request.source,
			})
		},
	};

	// Store so `tasks:getTaskExecution` can find it by ID.
	Service
		.environment
		.ApplicationState
		.Feature
		.Tasks
		.Insert(TaskID, Definition.clone());

	// Notify Sky to start the task in the workbench.
	match Service.environment.ApplicationHandle.emit(
		"sky://task/execute",
		json!({
			"id":         TaskID,
			"name":       Request.name,
			"source":     Request.source,
			"definition": Definition,
		}),
	) {
		Ok(()) => {
			Ok(Response::new(ExecuteTaskResponse {
				task_id:TaskID as u32,
				success:true,
			}))
		},

		Err(Error) => {
			Err(tonic::Status::internal(format!("task.execute: {}", Error)))
		},
	}
}
