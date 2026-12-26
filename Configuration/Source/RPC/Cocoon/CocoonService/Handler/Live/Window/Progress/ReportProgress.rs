//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Progress::ReportProgress: updates progress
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
//!   `sky://progress/update` with `{handle, increment, message}` and returns
//!   `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not track progress state or validate the increment.

/// Emits `sky://progress/update` with the handle, increment and message.
pub async fn Fn(
	Service:&Struct,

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

use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{Empty, ReportProgressRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
