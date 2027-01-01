//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::AttachToProcess: reattach to a PTY
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads a terminal id
//!   from `Arguments[0]` (number or `{id}`) and returns `{id, pid}` from
//!   `GetTerminalProcessID` when the terminal exists.
//! - `MUST` treat id `0` as absent and return `null`.
//! - Refuses an unknown terminal id when `GetTerminalProcessID` returns
//!   `Ok(None)` by logging and returning `null` (mechanism: `match`).
//! - Refuses provider errors when `GetTerminalProcessID` returns `Err` by
//!   logging and returning `null` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not reattach the PTY itself; it only reports the existing pid.
//! - Never returns `Err`; all failures are logged and mapped to `null`.

/// Reattaches the workbench to an existing Mountain-owned terminal.
///
/// Returns `{ "id": <id>, "pid": <pid> }` when the terminal exists, otherwise
/// `null`.
pub async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	Arguments: Vec<Value>,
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

		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"Terminal:AttachToProcess",
			),
		);
	}

	let Provider: Arc<dyn Terminal::Provider::TerminalProviderTrait> =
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

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Terminal:AttachToProcess",
				),
			)
		},

		Err(Error) => {
			dev_log!(
				"terminal",
				"warn: [AttachToProcess] id={} error: {}",
				TerminalID,
				Error
			);

			Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Terminal:AttachToProcess",
				),
			)
		},
	}
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Services::Surface::{
		Terminal,
		Terminal::Provider::TerminalProviderTrait as _,
	},
};
use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
