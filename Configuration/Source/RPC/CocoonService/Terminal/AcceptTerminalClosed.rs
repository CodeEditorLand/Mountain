//! # LibraryMountain::RPC::CocoonService::Terminal::AcceptTerminalClosed: forwards terminal close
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
use serde_json::json;

use tauri::Emitter;

use tonic::{Response, Status};

use Vine::Generated::{Empty, TerminalClosedNotification};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits `sky://terminal/exit` for `Request.terminal_id` and returns `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminalClosedNotification,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Terminal closed: {}",

		Request.terminal_id
	);

	let _ = Service
		.Environment
		.ApplicationHandle
		.emit("sky://terminal/exit", json!({ "id": Request.terminal_id }));

	Ok(Response::new(Empty {}))
}
