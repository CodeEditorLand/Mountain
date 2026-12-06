//! Pipe text into a terminal's PTY stdin. Used both for direct
//! key forwarding (xterm.js → Mountain → PTY) and for
//! programmatic input (`vscode.window.terminals[…].sendText`).

use std::sync::Arc;

use CommonLibrary::Terminal;

use CommonLibrary::Terminal::Provider::Trait as _;
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_string,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TerminalID =
		Arguments.first().and_then(|V| V.as_u64()).ok_or_else(|| {
			"terminal:sendText requires terminal_id as first argument"
				.to_string()
		})?;

	let Text = arg_string(&Arguments, 1);

	RunTime
		.Environment
		.SendTextToTerminal(TerminalID, Text)
		.await
		.map(|()| Value::Null)
		.map_err(|Error| format!("terminal:sendText failed: {}", Error))
}
