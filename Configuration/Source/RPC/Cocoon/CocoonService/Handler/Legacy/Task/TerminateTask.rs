//! # LibraryMountain::RPC::Cocoon::CocoonService::Task::TerminateTask: forwards task termination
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://task/terminate` with `{id: Request.task_id}` and returns `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not confirm that the task existed or stopped.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits `sky://task/terminate` for `Request.task_id` and returns `Empty`.
pub async fn Fn(
	Service:&Struct,

	Request:TerminateTaskRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] terminate_task: id={}",

		Request.task_id
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://task/terminate",

		json!({ "id": Request.task_id }),
	);

	// A terminated run is no longer active: drop it from the registry so the
	// execution lookup stops returning its definition.
	#[cfg(not(feature = "ReactorTasks"))]
	Service
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.Remove(u64::from(Request.task_id));

	#[cfg(feature = "ReactorTasks")]
	Service
		.Environment
		.ApplicationState
		.Feature
		.Tasks
		.Remove(u64::from(Request.task_id))
		.await;

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{Empty, TerminateTaskRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
