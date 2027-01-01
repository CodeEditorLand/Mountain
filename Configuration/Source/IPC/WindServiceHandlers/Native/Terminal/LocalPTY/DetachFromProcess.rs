//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::DetachFromProcess: acknowledge PTY detach
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: logs the terminal
//!   id from `Arguments[0]` and returns `null`.
//! - `MUST NOT` stop, dispose or otherwise alter the PTY; Mountain keeps it
//!   running so output can be replayed on the next attach.
//!
//! ## Limits
//!
//! - Does not notify the terminal provider or change any state.
//! - Never returns `Err`; a missing or malformed id is logged as `0`.

/// Acknowledges a workbench detach from a live PTY without altering it.
pub async fn Fn(
	_RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
) -> Result<Value, String> {
	dev_log!(
		"terminal",
		"[DetachFromProcess] id={} (PTY kept alive; output buffer \
		 accumulating for next attach)",
		(match Arguments.first() {
			Some(Value::Number(N)) => N.as_u64().unwrap_or(0),

			Some(Value::Object(Obj)) => {
				M!(Obj |> Key("id") |> Numbered |> Default)
			},

			_ => 0,
		})
	);

	// Mountain intentionally keeps the PTY alive - no action needed.
	// The next `localPty:attachToProcess` or `sky:replay-events` will
	// drain the output buffer back to the renderer.
	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:DetachFromProcess",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
