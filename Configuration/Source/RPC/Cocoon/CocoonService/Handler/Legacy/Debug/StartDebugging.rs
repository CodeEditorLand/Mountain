//! # LibraryMountain::RPC::Cocoon::CocoonService::Debug::StartDebugging: open a debug session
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
//! - `Fn(Service, Request) -> Result<Response<StartDebuggingResponse>,
//!   Status>`: builds a debug configuration from the request, calls
//!   `Common::Debug::Trait::StartDebugging` on the environment (which resolves
//!   the adapter descriptor, spawns or connects the DAP adapter and registers
//!   the session), emits `sky://debug/start` with the returned session id,
//!   debug type and configuration, and returns `success: true`.
//! - `MUST` return the provider's session id in the `sky://debug/start`
//!   payload; the provider owns session identity
//!   (`Hosted::Identity::UUID::Mint()`).
//! - Refuses a provider failure with `Status::internal("debug.start: ...")` and
//!   an emit failure with the same prefix (mechanism: `match` on `Result`).
//!
//! ## Limits
//!
//! - The typed RPC is not part of the current `Vine.CocoonService` service
//!   definition (the generic `ProcessMountainRequest` lane replaced per-method
//!   RPCs); the handler is kept complete for a future service re-exposure.
//! - Does not await the adapter's `initialize` response; the session is
//!   registered as soon as the adapter process/pipe is connected.
//! - Does not roll back a session when the `sky://debug/start` emit fails.

/// Starts a debug session, logging its type and emitting `sky://debug/start`.
///
/// # Errors
///
/// Returns `Status::internal` when the Tauri event cannot be emitted.
pub async fn Fn(
	Service:&Struct,

	Request:StartDebuggingRequest,
) -> Result<Response<StartDebuggingResponse>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] start_debugging: type={}",

		Request.debug_type
	);

	let Configuration = match Request.configuration.as_ref() {
		Some(Configuration) => {
			json!({
				"name": Configuration.name,
				"options": Configuration.options,
				"request": Configuration.request,
				"type": if Configuration.r#type.is_empty() {
					Request.debug_type.clone()
				} else {
					Configuration.r#type.clone()
				},
			})
		},

		None => json!({ "type": Request.debug_type.clone() }),
	};

	let SessionID = match Service
		.Environment
		.StartDebugging(None, Configuration.clone())
		.await
	{
		Ok(SessionID) => SessionID,

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] start_debugging failed: {}",

				Error
			);

			return Err(Status::internal(format!("debug.start: {}", Error)));
		},
	};

	match Service.Environment.ApplicationHandle.emit(
		"sky://debug/start",

		json!({
			"configuration": Configuration,
			"debugType": Request.debug_type,
			"sessionId": SessionID,
		}),
	) {
		Ok(()) => Ok(Response::new(StartDebuggingResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!("debug.start: {}", Error)))
		},
	}
}

use Common::Debug::Trait as _;

use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{StartDebuggingRequest, StartDebuggingResponse};

use crate::{RPC::CocoonService::Struct, dev_log};
