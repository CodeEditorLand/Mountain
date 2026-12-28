//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal::AcceptTerminalProcessData: forwards terminal output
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
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: lossily
//!   decodes `Request.data` as UTF-8, emits `sky://terminal/data` with `{data,
//!   id}` and returns `Empty`.
//!
//! ## Limits
//!
//! - Invalid UTF-8 is replaced with U+FFFD, not rejected.
//! - Does not report emission failures: the result is discarded.
//! - Does not preserve raw bytes or chunk boundaries.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Emits lossy-decoded terminal output on `sky://terminal/data`.
pub async fn Fn(
	Service:&Struct,

	Request:TerminalDataNotification,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Terminal data for {}: {} bytes",

		Request.terminal_id,

		Request.data.len()
	);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://terminal/data",

		json!({ "data": String::from_utf8_lossy(&Request.data).to_string(), "id": Request.terminal_id }),
	);

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{Empty, TerminalDataNotification};

use crate::{RPC::CocoonService::Struct, dev_log};
