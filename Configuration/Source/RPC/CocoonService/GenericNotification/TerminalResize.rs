//! # LibraryMountain::RPC::CocoonService::GenericNotification::TerminalResize: `terminal.resize` alias
//!
//! ## Contract
//!
//! - `RequestFrom(<Params>) -> ResizeTerminalRequest`: reads the terminal id
//!   from `terminalId` / `terminal_id` / `id` or `handle` (a number or a
//!   `terminal:<id>` string), `cols` / `columns` (default `80`) and `rows`
//!   (default `24`).
//! - `Fn(<Service>, <Params>)`: delegates to
//!   `RPC::CocoonService::Terminal::ResizeTerminal::Fn` with the parsed
//!   request, so the PTY resizes and `sky://terminal/resize` fires.
//!
//! ## Limits
//!
//! - Does not validate the terminal id; a missing or unparsable id becomes `0`.
//! - The delegated handler clamps dimensions to at least `1` and casts them to
//!   `u16`.
use serde_json::Value;
use Vine::Generated::ResizeTerminalRequest;

use crate::RPC::CocoonService::CocoonServiceImpl;

/// Builds a `ResizeTerminalRequest` from legacy `terminal.resize` parameters.
pub fn RequestFrom(Params:&Value) -> ResizeTerminalRequest {
	let DirectID = Params
		.get("terminalId")
		.or_else(|| Params.get("terminal_id"))
		.or_else(|| Params.get("id"))
		.and_then(Value::as_u64);

	let TerminalID = match DirectID {
		Some(Number) => Number as u32,

		None => match Params.get("handle") {
			Some(Value::Number(Number)) => Number.as_u64().unwrap_or(0) as u32,

			Some(Value::String(Text)) => Text
				.trim_start_matches("terminal:")
				.parse::<u32>()
				.unwrap_or(0),

			_ => 0,
		},
	};

	let Cols = Params
		.get("cols")
		.or_else(|| Params.get("columns"))
		.and_then(Value::as_u64)
		.unwrap_or(80) as u32;

	let Rows = Params
		.get("rows")
		.and_then(Value::as_u64)
		.unwrap_or(24) as u32;

	ResizeTerminalRequest { terminal_id: TerminalID, cols: Cols, rows: Rows }
}

/// Resize a terminal through the existing `ResizeTerminal` handler.
pub async fn Fn(Service:&CocoonServiceImpl, Params:&Value) {
	let _ = crate::RPC::CocoonService::Terminal::ResizeTerminal::Fn(
		Service,
		RequestFrom(Params),
	)
	.await;
}
