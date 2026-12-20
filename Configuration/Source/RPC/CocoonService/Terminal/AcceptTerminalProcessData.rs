//! # Mountain::RPC::CocoonService::Terminal::AcceptTerminalProcessData: forwards terminal output
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: lossily
//!   decodes `Request.data` as UTF-8, emits `sky://terminal/data` with `{data,
//!   id}` and returns `Empty`.
//!
//! ## Limits
//!
//! - Invalid UTF-8 is replaced with U+FFFD, not rejected.
//! - Does not report emission failures: the result is discarded.
//! - Does not preserve raw bytes or chunk boundaries.
use serde_json::json;
use tauri::Emitter;
use tonic::{Response, Status};
use Vine::Generated::{Empty, TerminalDataNotification};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Emits lossy-decoded terminal output on `sky://terminal/data`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:TerminalDataNotification,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Terminal data for {}: {} bytes",
		Request.terminal_id,
		Request.data.len()
	);

	let DataString = String::from_utf8_lossy(&Request.data).to_string();

	let _ = Service.Environment.ApplicationHandle.emit(
		"sky://terminal/data",
		json!({ "data": DataString, "id": Request.terminal_id }),
	);

	Ok(Response::new(Empty {}))
}
