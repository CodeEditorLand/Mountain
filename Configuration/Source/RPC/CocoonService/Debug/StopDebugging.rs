//! # Mountain::RPC::CocoonService::Debug::StopDebugging
//!
//! ## What this is
//!
//! Stops an active debug session: emits `sky://debug/sessionEnd` (not `/stop`
//! — Sky listens on the former at `SkyBridge.ts:2234`, matching
//! `DebugProvider.rs:351`).
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, StopDebuggingRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:StopDebuggingRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] stop_debugging: session={}",
		Request.session_id
	);

	let _ = Service.environment.ApplicationHandle.emit(
		"sky://debug/sessionEnd",
		json!({ "sessionId": Request.session_id }),
	);

	Ok(Response::new(Empty {}))
}
