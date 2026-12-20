//! # Mountain::RPC::CocoonService::Debug::StartDebugging: open a debug session
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<StartDebuggingResponse>,
//!   Status>`: logs the debug type, mints a `debug-<n>` session id, emits
//!   `sky://debug/start` with the optional configuration (`name`, `request`,
//!   `type`), debug type and session id, and returns `success: true`.
//! - `MUST` allocate each session id from the atomic monotonic counter
//!   `NextDebugSessionID` (`fetch_add(1, Relaxed)`), so two calls never share
//!   an id.
//! - Refuses an emit failure with `Status::internal("debug.start: ...")`
//!   (mechanism: `match` on `emit`).
//!
//! ## Limits
//!
//! - Does not persist, track or stop the session; the emitted event is the only
//!   record.
//! - Does not roll back the session id when the emit fails.
//!
//! Implementation detail: `NextDebugSessionID` is read by `Fn` alone, so it
//! lives here rather than at its own address.
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{StartDebuggingRequest, StartDebuggingResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Monotonic counter for debug session identifiers. Process-unique even
/// when multiple sessions start within the same millisecond.
static NextDebugSessionID:AtomicU64 = AtomicU64::new(1);

/// Starts a debug session, logging its type and emitting `sky://debug/start`.
///
/// # Errors
///
/// Returns `Status::internal` when the Tauri event cannot be emitted.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:StartDebuggingRequest,
) -> Result<Response<StartDebuggingResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] start_debugging: type={}",
		Request.debug_type
	);

	let SessionIdentifier =
		format!("debug-{}", NextDebugSessionID.fetch_add(1, Ordering::Relaxed));

	match Service.Environment.ApplicationHandle.emit(
		"sky://debug/start",
		json!({
			"configuration": Request.configuration.as_ref().map(|C| json!({
				"name": C.name,
				"request": C.request,
				"type": C.r#type,
			})),
			"debugType": Request.debug_type,
			"sessionId": SessionIdentifier,
		}),
	) {
		Ok(()) => Ok(Response::new(StartDebuggingResponse { success:true })),

		Err(Error) => {
			Err(tonic::Status::internal(format!("debug.start: {}", Error)))
		},
	}
}
