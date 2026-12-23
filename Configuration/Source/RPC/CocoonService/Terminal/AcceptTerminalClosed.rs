//! # LibraryMountain::RPC::CocoonService::Terminal::AcceptTerminalClosed: forwards terminal close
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
//!   `sky://terminal/exit` with `{id: Request.terminal_id}` and returns
//!   `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not track terminal state.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{Empty, TerminalClosedNotification};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://terminal/exit` for `Request.terminal_id` and returns `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminalClosedNotification,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Terminal closed: {}",
		Request.terminal_id
	);

	let _ = Service
		.Environment
		.ApplicationHandle
		.emit("sky://terminal/exit", json!({ "id": Request.terminal_id }));

	Ok(Response::new(Empty {}))
}
