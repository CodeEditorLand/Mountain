//! # Mountain::RPC::CocoonService::Output::ShowOutput
//!
//! ## What this is
//!
//! Shows an output channel in the workbench panel via `sky://output/show` with
//! `{channel}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, ShowOutputRequest};

use crate::RPC::CocoonService::CocoonServiceImpl;

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowOutputRequest,
) -> Result<Response<Empty>, Status> {
	let _ = Service
		.environment
		.ApplicationHandle
		.emit("sky://output/show", json!({ "channel": Request.channel_id }));

	Ok(Response::new(Empty {}))
}
