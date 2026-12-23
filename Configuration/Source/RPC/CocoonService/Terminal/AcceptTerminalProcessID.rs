//! # LibraryMountain::RPC::CocoonService::Terminal::AcceptTerminalProcessID: forwards terminal PID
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
//!   `sky://terminal/processId` with `{id, pid}` and returns `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not validate the PID against a live process.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{Empty, TerminalProcessIdNotification};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://terminal/processId` with the terminal ID and resolved PID.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminalProcessIdNotification,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Terminal PID: {} for terminal {}",
		Request.process_id,
		Request.terminal_id
	);

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://terminal/processId",
		json!({ "id": Request.terminal_id, "pid": Request.process_id }),
	);

	Ok(Response::new(Empty {}))
}
