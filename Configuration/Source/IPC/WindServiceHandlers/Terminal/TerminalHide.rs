//! # Mountain::IPC::WindServiceHandlers::Terminal::TerminalHide
//!
//! ## What this is
//!
//! Hides a terminal panel without disposing the underlying PTY (the child
//! keeps running; `TerminalShow` reopens the same session), mirroring
//! `vscode.Terminal.hide()`.
//!
//! ## What it refuses
//!
//! - Hide failures: returned as `"terminal:hide failed: …"`.

use std::sync::Arc;

use CommonLibrary::{Terminal, Terminal::Provider::Trait as _};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_u64,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TerminalID = arg_u64(&Arguments, 0);

	RunTime
		.Environment
		.HideTerminal(TerminalID)
		.await
		.map(|()| Value::Null)
		.map_err(|Error| format!("terminal:hide failed: {}", Error))
}
