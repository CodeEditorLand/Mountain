//! # LibraryMountain::RPC::CocoonService::Terminal::AcceptTerminalOpened: forwards terminal open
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
//!   `sky://terminal/create` with `{id, name, pid: 0}` and returns `Empty`.
//! - `MUST` send `pid: 0` as a placeholder until `AcceptTerminalProcessID`
//!   delivers the resolved PID.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not include a working directory or other terminal metadata.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{Empty, TerminalOpenedNotification};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://terminal/create` with the terminal ID, name and a zero PID.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminalOpenedNotification,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Terminal opened notification: {} (ID: {})",
		Request.name,
		Request.terminal_id
	);

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://terminal/create",
		json!({ "id": Request.terminal_id, "name": Request.name, "pid": 0 }),
	);

	Ok(Response::new(Empty {}))
}
