//! # LibraryMountain::RPC::Cocoon::CocoonService::Task::ExecuteTask: forwards task execution
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; its `sky://` emit is excluded from `SkyChannels.ts` `EmittedFrom`
//!   because `Derive::SkyChannel::Extract` skips `//! ## Legacy` modules.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<ExecuteTaskResponse>,
//!   Status>`: allocates a run-ID, stores the task definition JSON under that
//!   ID, emits `sky://task/execute` with `{definition, id, name, source}` and
//!   returns the ID as `task_id` with `success: true`.
//! - Refuses an emit failure with `Status::internal` prefixed `"task.execute:
//!   "` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not start or await the task: only emits the request to Sky.
//! - Does not roll back the stored definition when emission fails.
//! - Casts `TaskID` to `u32` in the response.

/// Allocates a task ID, records the definition and emits `sky://task/execute`.
///
/// # Errors
///
/// Returns `Status::internal` when the `sky://task/execute` emit fails.
pub async fn Fn(
	Service:&Struct,

	Request:ExecuteTaskRequest,
) -> Result<Response<ExecuteTaskResponse>, Status> {

	// Allocate a stable run-ID from the execution registry.
	#[cfg(not(feature = "ReactorTasks"))]
	let TaskID = Service.Environment.ApplicationState.Feature.Tasks.NextID();

	#[cfg(feature = "ReactorTasks")]
	let TaskID =
		Service.Environment.ApplicationState.Feature.Tasks.NextID().await;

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
	#[cfg(not(feature = "ReactorTasks"))]
	Service
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.Insert(TaskID, Definition.clone());

	#[cfg(feature = "ReactorTasks")]
	Service
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.Insert(TaskID, Definition.clone())
		.await;

	// Notify Sky to start the task in the workbench.
	match Service.Environment.ApplicationHandle.emit(
		"sky://task/execute",

		json!({
			"definition": Definition,
			"id":         TaskID,
			"name":       Request.name,
			"source":     Request.source,
		}),
	) {
		Ok(()) => {
			Ok(Response::new(ExecuteTaskResponse {
				success:true,
				task_id:TaskID as u32,
			}))
		},

		Err(Error) => {
			Err(tonic::Status::internal(format!("task.execute: {}", Error)))
		},
	}
}

use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{ExecuteTaskRequest, ExecuteTaskResponse};

use crate::{RPC::CocoonService::Struct, dev_log};
