//! # Debug::StartDebugging: open a debug session
//!
//! ## What this is
//!
//! Mints a session id, emits `sky://debug/start` so the workbench can render
//! the debug toolbar and console, and acknowledges the gRPC call.
//!
//! ## What it refuses
//!
//! - A repeated session id: the counter is atomic and monotonic, so two
//!   sessions started in the same millisecond still differ.
//! - A silent start: the call logs the debug type before it emits.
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
