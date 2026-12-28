//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal::AcceptTerminalProcessID: forwards terminal PID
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
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits `sky://terminal/processId` with the terminal ID and resolved PID.
pub async fn Fn(
	Service:&Struct,

	Request:TerminalProcessIDNotification,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Terminal PID: {} for terminal {}",

		Request.process_id,

		Request.terminal_id
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://terminal/processId",

		json!({ "id": Request.terminal_id, "pid": Request.process_id }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{Empty, TerminalProcessIDNotification};

use crate::{RPC::CocoonService::Struct, dev_log};
