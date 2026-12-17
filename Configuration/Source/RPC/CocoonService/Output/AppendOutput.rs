//! # Mountain::RPC::CocoonService::Output::AppendOutput
//!
//! ## What this is
//!
//! Appends text to an output channel via `sky://output/append` with
//! `{channel, text}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{AppendOutputRequest, Empty};

use crate::RPC::CocoonService::CocoonServiceImpl;

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:AppendOutputRequest,
) -> Result<Response<Empty>, Status> {
	let _ = Service.environment.ApplicationHandle.emit(
		"sky://output/append",
		json!({ "channel": Request.channel_id, "text": Request.value }),
	);

	Ok(Response::new(Empty {}))
}
