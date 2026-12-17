//! # Mountain::IPC::WindServiceHandlers::Terminal::DetachFromProcess
//!
//! ## What this is
//!
//! Wire method `localPty:detachFromProcess`: signals that the workbench is
//! detaching from a live PTY (id in argument 0, numeric or `{id}`); Mountain
//! keeps the PTY running and accumulating output so `sky:replay-events` can
//! replay missed data on reattach.
//!
//! ## What it refuses
//!
//! - Nothing at this level: always returns `null` (the workbench treats any
//!   truthy resolve as acknowledged).

use std::sync::Arc;

use serde_json::Value;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	_RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TerminalID = match Arguments.first() {
		Some(Value::Number(N)) => N.as_u64().unwrap_or(0),

		Some(Value::Object(Obj)) => {
			M!(Obj |> Key("id") |> Numbered |> Default)
		},

		_ => 0,
	};

	dev_log!(
		"terminal",
		"[DetachFromProcess] id={} (PTY kept alive; output buffer \
		 accumulating for next attach)",
		TerminalID
	);

	// Mountain intentionally keeps the PTY alive - no action needed.
	// The next `localPty:attachToProcess` or `sky:replay-events` will
	// drain the output buffer back to the renderer.
	Ok(Value::Null)
}
