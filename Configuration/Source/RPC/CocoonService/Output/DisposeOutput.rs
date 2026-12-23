//! # LibraryMountain::RPC::CocoonService::Output::DisposeOutput: output channel disposal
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
//! - `Fn(&CocoonServiceImpl, DisposeOutputRequest) -> Result<Response<Empty>,
//!   Status>`: emits `sky://output/dispose` with `{ channel: Request.channel_id
//!   }` and returns `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failure: the `emit` error is discarded with `let
//!   _ =` and `Ok` is always returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{DisposeOutputRequest, Empty};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Emits `sky://output/dispose` for the requested channel and returns `Empty`.
///
/// # Errors
///
/// Never returns `Err`; the `Status` type is kept for the service signature.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:DisposeOutputRequest,
) -> Result<Response<Empty>, Status> {
	let _ = Service
		.Environment
		.ApplicationHandle
		.emit("sky://output/dispose", json!({ "channel": Request.channel_id }));

	Ok(Response::new(Empty {}))
}
