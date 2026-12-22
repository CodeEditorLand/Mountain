//! # LibraryMountain::RPC::CocoonService::Output::AppendOutput: append to an output channel
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: emits
//!   `sky://output/append` with `{channel: Request.channel_id, text:
//!   Request.value}` and replies `Empty`.
//! - `MUST` reply `Ok(Empty)` even when the emit fails (mechanism: `let _ =`
//!   discards the emit result).
//!
//! ## Limits
//!
//! - Emission errors are discarded silently; the caller cannot tell whether Sky
//!   received the text.
//! - Never returns `Err`.
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{AppendOutputRequest, Empty};

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Emit `sky://output/append` and reply `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:AppendOutputRequest,
) -> Result<Response<Empty>, Status> {

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://output/append",

		json!({ "channel": Request.channel_id, "text": Request.value }),
	);

	Ok(Response::new(Empty {}))
}
