//! # Mountain::RPC::CocoonService::Window::ReportProgress
//!
//! ## What this is
//!
//! Updates a progress notification: emits `sky://progress/update` with
//! `{handle, message, increment}`.
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, ReportProgressRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ReportProgressRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] report_progress: handle={}",
		Request.handle
	);

	let _ = Service.environment.ApplicationHandle.emit(
		"sky://progress/update",
		json!({
			"handle": Request.handle,
			"message": Request.message,
			"increment": Request.increment,
		}),
	);

	Ok(Response::new(Empty {}))
}
