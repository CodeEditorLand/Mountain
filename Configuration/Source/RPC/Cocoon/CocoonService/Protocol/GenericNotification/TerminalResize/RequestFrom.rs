//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::TerminalResize::RequestFrom: legacy resize request parser

/// Builds a `ResizeTerminalRequest` from legacy `terminal.resize` parameters.
pub fn Fn(Params: &Value) -> ResizeTerminalRequest {
	let Cols = M!(Params
		|> Key("cols")
		|> Or_Else(|| Params.get("columns"))
		|> Numbered
		|> Or(80)) as u32;

	let Rows = M!(Numbered(Params, "rows", 24)) as u32;

	ResizeTerminalRequest {
		terminal_id: match M!(Params
			|> Key("terminalId")
			|> Or_Else(|| Params.get("terminal_id"))
			|> Or_Else(|| Params.get("id"))
			|> Numbered)
		{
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
		},

		cols: Cols,

		rows: Rows,
	}
}

use serde_json::Value;
use Vine::Generated::ResizeTerminalRequest;
