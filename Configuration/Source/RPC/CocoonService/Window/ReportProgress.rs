//! # LibraryMountain::RPC::CocoonService::Window::ReportProgress: updates progress
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://progress/update` with `{handle, increment, message}` and returns
//!   `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not track progress state or validate the increment.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{Empty, ReportProgressRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://progress/update` with the handle, increment and message.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ReportProgressRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] report_progress: handle={}",

		Request.handle
	);

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://progress/update",

		json!({
			"handle": Request.handle,
			"increment": Request.increment,
			"message": Request.message,
		}),
	);

	Ok(Response::new(Empty {}))
}
