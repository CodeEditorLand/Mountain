//! # LibraryMountain::RPC::CocoonService::Output::ClearOutput: clear an output channel
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://output/clear` with `{channel: Request.channel_id}` and replies
//!   `Empty`.
//! - `MUST` reply `Ok(Empty)` even when the emit fails (mechanism: `let _ =`
//!   discards the emit result).
//!
//! ## Limits
//!
//! - Emission errors are discarded silently; the caller cannot tell whether Sky
//!   received the clear.
//! - Never returns `Err`.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{ClearOutputRequest, Empty};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Emit `sky://output/clear` and reply `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ClearOutputRequest,
) -> Result<Response<Empty>, Status> {

	let _ = Service
		.Environment
		.ApplicationHandle
		.emit("sky://output/clear", json!({ "channel": Request.channel_id }));

	Ok(Response::new(Empty {}))
}
