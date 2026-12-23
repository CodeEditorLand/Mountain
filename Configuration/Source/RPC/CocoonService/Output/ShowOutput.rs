//! # LibraryMountain::RPC::CocoonService::Output::ShowOutput: output channel display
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
//! - `Fn(&CocoonServiceImpl, ShowOutputRequest) -> Result<Response<Empty>,
//!   Status>`: emits `sky://output/show` with `{ channel: Request.channel_id }`
//!   and returns `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failure: the `emit` error is discarded with `let
//!   _ =` and `Ok` is always returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{Empty, ShowOutputRequest};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Emits `sky://output/show` for the requested channel and returns `Empty`.
///
/// # Errors
///
/// Never returns `Err`; the `Status` type is kept for the service signature.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ShowOutputRequest,
) -> Result<Response<Empty>, Status> {
	let _ = Service
		.Environment
		.ApplicationHandle
		.emit("sky://output/show", json!({ "channel": Request.channel_id }));

	Ok(Response::new(Empty {}))
}
