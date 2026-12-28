//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Progress::ShowProgress: start progress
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
//! - `Fn(Service, Request) -> Result<Response<ShowProgressResponse>, Status>`:
//!   mints a handle from the current Unix time in milliseconds and emits
//!   `sky://progress/start` with `{handle, title, cancellable, location}`.
//! - `MUST` return the minted handle even when emission fails: the `emit`
//!   result is discarded with `let _ =`.
//! - `MUST` truncate the millisecond clock to `u32` and fall back to `0` when
//!   the clock is before the Unix epoch (mechanism: `as u32` and
//!   `unwrap_or(0)`).
//!
//! ## Limits
//!
//! - Does not guarantee the notification reached the frontend: emission errors
//!   are ignored.
//! - Does not guarantee handle uniqueness: calls in the same millisecond return
//!   the same handle.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.

/// Starts a progress notification and returns its millisecond handle.
pub async fn Fn(
	Service:&Struct,

	Request:ShowProgressRequest,
) -> Result<Response<ShowProgressResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] show_progress: title={}",

		Request.title
	);

	let Handle = SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map(|D| D.as_millis() as u32)
		.unwrap_or(0);

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&Service.Environment.ApplicationHandle,

		"sky://progress/start",

		json!({
			"cancellable": Request.cancellable,
			"handle": Handle,
			"location": Request.location,
			"title": Request.title,
		}),
	);

	Ok(Response::new(ShowProgressResponse { handle:Handle }))
}

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::json;

use tonic::{Response, Status};

use Vine::Generated::{ShowProgressRequest, ShowProgressResponse};

use crate::{RPC::CocoonService::Struct, dev_log};
