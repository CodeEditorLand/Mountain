//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal::AcceptTerminalOpened: forwards terminal open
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
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits `sky://terminal/create` with the terminal ID, name and a zero PID.
pub async fn Fn(
	Service:&Struct,

	Request:TerminalOpenedNotification,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Terminal opened notification: {} (ID: {})",

		Request.name,

		Request.terminal_id
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://terminal/create",

		json!({ "id": Request.terminal_id, "name": Request.name, "pid": 0 }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{Empty, TerminalOpenedNotification};

use crate::{RPC::CocoonService::Struct, dev_log};
