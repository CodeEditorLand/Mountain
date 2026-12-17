//! # Mountain::IPC::WindServiceHandlers::Terminal::AttachToProcess
//!
//! ## What this is
//!
//! Wire method `localPty:attachToProcess`: reconnects the workbench to an
//! existing Mountain-owned PTY after a window reload (id in argument 0, numeric
//! or `{id}`), returning `{id, pid}` from `GetTerminalProcessID`.
//!
//! ## What it refuses
//!
//! - Id `0`, unknown ids or provider errors: logged and `null`.

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Terminal,
	Terminal::Provider::Trait as _,
};
use serde_json::{Value, json};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let TerminalID = match M!(Arguments |> First) {
		Some(Value::Number(N)) => N.as_u64().unwrap_or(0),

		Some(Value::Object(Obj)) => {
			M!(Obj |> Key("id") |> Numbered |> Default)
		},

		_ => 0,
	};

	if TerminalID == 0 {
		dev_log!(
			"terminal",
			"warn: [AttachToProcess] called with id=0, ignoring"
		);

		return Ok(Value::Null);
	}

	let Provider:Arc<dyn Terminal::Provider::Trait> =
		RunTime.Environment.Require();

	// Fetch the PID so the workbench can bind its tooltip + debug adapter.
	// If the terminal no longer exists the provider returns None.
	match Provider.GetTerminalProcessID(TerminalID).await {
		Ok(Some(PID)) => {
			dev_log!(
				"terminal",
				"[AttachToProcess] attached id={} pid={}",
				TerminalID,
				PID
			);

			Ok(json!({ "id": TerminalID, "pid": PID }))
		},

		Ok(None) => {
			dev_log!(
				"terminal",
				"warn: [AttachToProcess] id={} not found in active terminals",
				TerminalID
			);

			Ok(Value::Null)
		},

		Err(Error) => {
			dev_log!(
				"terminal",
				"warn: [AttachToProcess] id={} error: {}",
				TerminalID,
				Error
			);

			Ok(Value::Null)
		},
	}
}
