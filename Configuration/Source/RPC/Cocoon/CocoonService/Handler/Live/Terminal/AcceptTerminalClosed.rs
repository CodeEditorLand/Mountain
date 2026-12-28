//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal::AcceptTerminalClosed: forwards terminal close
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
//!   `sky://terminal/exit` with `{id: Request.terminal_id}` and returns
//!   `Empty`.
//!
//! ## Limits
//!
//! - Does not report emission failures: the result is discarded.
//! - Does not track terminal state.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits `sky://terminal/exit` for `Request.terminal_id` and returns `Empty`.
pub async fn Fn(
	Service:&Struct,

	Request:TerminalClosedNotification,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Terminal closed: {}",

		Request.terminal_id
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://terminal/exit",

		json!({ "id": Request.terminal_id }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{Empty, TerminalClosedNotification};

use crate::{RPC::CocoonService::Struct, dev_log};
