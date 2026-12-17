//! # Mountain::RPC::CocoonService::Output::ClearOutput
//!
//! ## What this is
//!
//! Clears an output channel via `sky://output/clear` with `{channel}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{ClearOutputRequest, Empty};

use crate::RPC::CocoonService::CocoonServiceImpl;

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ClearOutputRequest,
) -> Result<Response<Empty>, Status> {
	let _ = Service
		.environment
		.ApplicationHandle
		.emit("sky://output/clear", json!({ "channel": Request.channel_id }));

	Ok(Response::new(Empty {}))
}
