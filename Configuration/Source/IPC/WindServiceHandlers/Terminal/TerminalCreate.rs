//! # Mountain::IPC::WindServiceHandlers::Terminal::TerminalCreate
//!
//! ## What this is
//!
//! Wire method `terminal:create`: spawns a new PTY through
//! `Terminal::Provider::Trait::CreateTerminal`; `Options` carries shell path,
//! args, cwd, env and name, and the provider-assigned terminal id (`u64`) is
//! returned for subsequent send/show/dispose calls.
//!
//! ## What it refuses
//!
//! - Spawn failures: returned as `"terminal:create failed: …"`.

use std::sync::Arc;

use CommonLibrary::{Terminal, Terminal::Provider::Trait as _};
use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_val,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let Options = arg_val(&Arguments, 0);

	RunTime
		.Environment
		.CreateTerminal(Options)
		.await
		.map_err(|Error| format!("terminal:create failed: {}", Error))
}
