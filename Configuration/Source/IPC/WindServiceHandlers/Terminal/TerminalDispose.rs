//! # Mountain::IPC::WindServiceHandlers::Terminal::TerminalDispose
//!
//! ## What this is
//!
//! Wire method `terminal:dispose`: closes a PTY, kills its child and drops the
//! entry from the provider's terminal registry; idempotent (already-disposed
//! ids surface as a logged warning, not an error).
//!
//! ## What it refuses
//!
//! - A missing or non-integer id: `"terminal:dispose requires terminal_id as
//!   first argument"`; dispose failures: `"terminal:dispose failed: …"`.

use std::sync::Arc;

use CommonLibrary::{Terminal, Terminal::Provider::Trait as _};
use serde_json::Value;

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TerminalID =
		Arguments.first().and_then(|V| V.as_u64()).ok_or_else(|| {
			"terminal:dispose requires terminal_id as first argument"
				.to_string()
		})?;

	RunTime
		.Environment
		.DisposeTerminal(TerminalID)
		.await
		.map(|()| Value::Null)
		.map_err(|Error| format!("terminal:dispose failed: {}", Error))
}
