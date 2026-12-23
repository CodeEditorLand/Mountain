//! # LibraryMountain::RPC::CocoonService::Output::AppendOutput: append to an output channel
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
//!   `sky://output/append` with `{channel: Request.channel_id, text:
//!   Request.value}` and replies `Empty`.
//! - `MUST` reply `Ok(Empty)` even when the emit fails (mechanism: `let _ =`
//!   discards the emit result).
//!
//! ## Limits
//!
//! - Emission errors are discarded silently; the caller cannot tell whether Sky
//!   received the text.
//! - Never returns `Err`.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{AppendOutputRequest, Empty};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Emit `sky://output/append` and reply `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:AppendOutputRequest,
) -> Result<Response<Empty>, Status> {
	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://output/append",
		json!({ "channel": Request.channel_id, "text": Request.value }),
	);

	Ok(Response::new(Empty {}))
}
