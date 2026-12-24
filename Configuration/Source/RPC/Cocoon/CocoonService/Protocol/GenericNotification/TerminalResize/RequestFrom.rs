//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::TerminalResize::RequestFrom: legacy resize request parser

use serde_json::Value;
use Vine::Generated::ResizeTerminalRequest;

/// Builds a `ResizeTerminalRequest` from legacy `terminal.resize` parameters.
pub fn Fn(Params:&Value) -> ResizeTerminalRequest {
	let DirectID = Params
		.get("terminalId")
		.or_else(|| Params.get("terminal_id"))
		.or_else(|| Params.get("id"))
		.and_then(Value::as_u64);

	let TerminalID = match DirectID {
		Some(Number) => Number as u32,

		None => {
			match Params.get("handle") {
				Some(Value::Number(Number)) => {
					Number.as_u64().unwrap_or(0) as u32
				},

				Some(Value::String(Text)) => {
					Text.trim_start_matches("terminal:")
						.parse::<u32>()
						.unwrap_or(0)
				},

				_ => 0,
			}
		},
	};

	let Cols = Params
		.get("cols")
		.or_else(|| Params.get("columns"))
		.and_then(Value::as_u64)
		.unwrap_or(80) as u32;

	let Rows = Params.get("rows").and_then(Value::as_u64).unwrap_or(24) as u32;

	ResizeTerminalRequest { terminal_id:TerminalID, cols:Cols, rows:Rows }
}
