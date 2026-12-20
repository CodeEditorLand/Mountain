//! # Mountain::RPC::CocoonService::Debug::StopDebugging: end a debug session
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<Empty>, Status>`: logs the
//!   session id, emits `sky://debug/sessionEnd` with `sessionId`, and returns
//!   `Empty`.
//! - `MUST` use the `sky://debug/sessionEnd` channel for session termination.
//!
//! ## Limits
//!
//! - Does not report emit failures: `let _ =` discards the result and
//!   `Ok(Empty)` is returned on every path.
//! - Does not verify that the session id exists or is active.
//!
//! Because: Sky listens on `sky://debug/sessionEnd`, not `sky://debug/stop`.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{Empty, StopDebuggingRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://debug/sessionEnd` for the requested session and returns
/// `Empty`.
///
/// # Errors
///
/// Never returns `Err`: the emission result is discarded.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:StopDebuggingRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] stop_debugging: session={}",

		Request.session_id
	);

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://debug/sessionEnd",

		json!({ "sessionId": Request.session_id }),
	);

	Ok(Response::new(Empty {}))
}
