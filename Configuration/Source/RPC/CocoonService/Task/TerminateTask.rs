//! # Mountain::RPC::CocoonService::Task::TerminateTask
//!
//! ## What this is
//!
//! Forwards a task-termination request to Sky over `sky://task/terminate` with
//! `{id}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, TerminateTaskRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminateTaskRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] terminate_task: id={}",
		Request.task_id
	);

	let _ = Service
		.environment
		.ApplicationHandle
		.emit("sky://task/terminate", json!({ "id": Request.task_id }));

	Ok(Response::new(Empty {}))
}
