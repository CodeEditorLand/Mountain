//! # LibraryMountain::RPC::CocoonService::Window::ReportProgress: updates progress
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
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
