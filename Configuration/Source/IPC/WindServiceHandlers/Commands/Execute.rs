//! # Mountain::IPC::WindServiceHandlers::Commands::Execute: command execution
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: delegates the command id to the
//!   `VSCodeAPI/commands/executeCommand` tile
//!   (`VSCodeAPI::commands::executeCommand::Resolve(&args_json)`), executes it
//!   with slot 1 as its argument, emits `sky://commands/executed` to the
//!   renderer, notifies Cocoon `$acceptCommandExecuted`, and returns the
//!   command result.
//! - `MUST` emit and notify after a successful execution with `{ "arguments":
//!   <remaining args>, "command": <id> }` (mechanism: `?` early return on
//!   execution error).
//! - Refuses a missing or non-string command id with `"commands:execute
//!   requires string command_id as first argument"` (mechanism: explicit
//!   refusal before the tile call).
//! - Refuses execution failures with `"commands:execute failed: <error>"`
//!   (mechanism: `Result` / `Context`).
//!
//! ## Limits
//!
//! - Does not surface emit or Cocoon notification failures; both are ignored.
//! - Does not pass more than the first argument to `ExecuteCommand`; all
//!   remaining arguments are still forwarded in the event payload.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

/// Executes one command and broadcasts its completion to the renderer and
/// Cocoon.
///
/// # Errors
///
/// Returns an error when slot 0 is missing or not a string, or when the
/// command execution fails.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use Common::Command::{Executor, Executor::Trait as _};

	let CommandID = match Arguments.first().and_then(Value::as_str) {
		Some(Text) => {
			let Args_JSON = serde_json::to_string(&Arguments)
				.unwrap_or_else(|_| "[]".to_string());

			let Instruction =
				crate::Tile::Dispatch(
				crate::VSCodeAPI::commands::executeCommand::SURFACE,
				&Args_JSON,
			)
					.unwrap_or_else(|_| "{}".to_string());

			let Parsed:Value =
				serde_json::from_str(&Instruction).unwrap_or(Value::Null);

			Parsed
				.get("command")
				.and_then(Value::as_str)
				.unwrap_or(Text)
				.to_string()
		},

		None => {
			return Err(
				"commands:execute requires string command_id as first argument"
					.to_string(),
			);
		},
	};

	let CommandArgs:Vec<Value> = Arguments.into_iter().skip(1).collect();

	let Argument = M!(CommandArgs |> First |> Clone |> Default);

	dev_log!("ipc", "commands:execute id={}", CommandID);

	let Result = M!(RunTime
		.Environment
		.ExecuteCommand(CommandID.clone(), Argument)
		.await
		|> Context("commands:execute failed"));

	let _ = RunTime.Environment.ApplicationHandle.emit(
		"sky://commands/executed",
		json!({ "arguments": CommandArgs, "command": CommandID }),
	);

	// Dual-emit to Cocoon via Vine so `vscode.commands.onDidExecuteCommand`
	// callbacks fire inside extensions running in the Node.js extension host.
	// The Tauri-emit above only reaches the renderer (Sky); Cocoon cannot
	// listen for `sky://*` events directly because there is no Tauri runtime
	// in Node. Cocoon's `Services/Handler/Notification/Handler.ts` maps
	// `$acceptCommandExecuted` -> `Emitter.emit("commands.executed", payload)`
	// which the `Commands/Namespace.ts` `onDidExecuteCommand` subscriber
	// listens to. Fire-and-forget; failure is non-fatal (the Tauri-emit
	// already reached the renderer-side observers).
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$acceptCommandExecuted".to_string(),
		json!({ "arguments": CommandArgs, "command": CommandID }),
	)
	.await;

	Result
}
