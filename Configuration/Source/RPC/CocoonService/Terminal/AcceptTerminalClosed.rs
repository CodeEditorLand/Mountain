//! # Mountain::RPC::CocoonService::Terminal::AcceptTerminalClosed
//!
//! ## What this is
//!
//! Forwards a terminal-closed notification to Sky on `sky://terminal/exit`
//! with `{id}` (`/closed` had no consumer).
//!
//! ## What it refuses
//!
//! - Nothing locally: emission errors are ignored and `Empty` returned.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use ::Vine::Generated::{Empty, TerminalClosedNotification};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
		.environment
		.ApplicationHandle
		.emit("sky://terminal/exit", json!({ "id": Request.terminal_id }));

	Ok(Response::new(Empty {}))
}
