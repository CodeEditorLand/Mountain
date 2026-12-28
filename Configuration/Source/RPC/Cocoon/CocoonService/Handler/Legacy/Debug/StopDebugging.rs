//! # LibraryMountain::RPC::Cocoon::CocoonService::Debug::StopDebugging: end a debug session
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
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: logs the
//!   session id and delegates to `Common::Debug::Trait::StopDebugging` (which
//!   sends a DAP `disconnect`, drops the session, notifies Cocoon
//!   `$onDidTerminateDebugSession` and emits `sky://debug/sessionEnd`), then
//!   returns `Empty`.
//! - `MUST` use the `sky://debug/sessionEnd` channel for session termination;
//!   the handler only emits it itself when the provider call fails.
//!
//! ## Limits
//!
//! - Does not report provider or emit failures: they are logged and `Ok(Empty)`
//!   is returned on every path.
//! - Does not verify that the session id exists or is active.
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the
//!   outcome and counts it with a bounded failed-emit gap under
//!   `ReactorBestEffort`; the emit result is discarded with `let _ =`.
//!
//! Because: Sky listens on `sky://debug/sessionEnd`, not `sky://debug/stop`.

/// Emits `sky://debug/sessionEnd` for the requested session and returns
/// `Empty`.
///
/// # Errors
///
/// Never returns `Err`: the emission result is discarded.
pub async fn Fn(
	Service:&Struct,

	Request:StopDebuggingRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] stop_debugging: session={}",

		Request.session_id
	);

	match Service.Environment.StopDebugging(Request.session_id.clone()).await {
		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] stop_debugging failed for {}: {}",

				Request.session_id,

				Error
			);

			// The provider owns session teardown; fall back to the renderer
			// notification so Sky still clears its debug view.
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&Service.Environment.ApplicationHandle,

				"sky://debug/sessionEnd",

				json!({ "sessionId": Request.session_id }),
			);
		},

		Ok(_) => {},
	}

	Ok(Response::new(Empty {}))
}

use serde_json::json;

use tonic::{Response, Status};

use Common::Debug::Trait as _;

use Vine::Generated::{Empty, StopDebuggingRequest};

use crate::{RPC::CocoonService::Struct, dev_log};
