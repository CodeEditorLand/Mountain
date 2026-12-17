//! # Mountain::IPC::WindServiceHandlers::Terminal::TerminalShow
//!
//! ## What this is
//!
//! Wire method `terminal:show`: brings a terminal to the foreground in the
//! panel; `PreserveFocus` keeps the active editor focused, mirroring
//! `vscode.Terminal.show(preserveFocus)`.
//!
//! ## What it refuses
//!
//! - Show failures: returned as `"terminal:show failed: …"`.

use std::sync::Arc;

use CommonLibrary::{Terminal, Terminal::Provider::Trait as _};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::{
		arg_bool,
		arg_u64,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TerminalID = arg_u64(&Arguments, 0);

	let PreserveFocus = arg_bool(&Arguments, 1);

	RunTime
		.Environment
		.ShowTerminal(TerminalID, PreserveFocus)
		.await
		.map(|()| Value::Null)
		.map_err(|Error| format!("terminal:show failed: {}", Error))
}
