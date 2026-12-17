//! # Mountain::IPC::WindServiceHandlers::Commands::Execute
//!
//! ## What this is
//!
//! Wire method `commands:execute`: dispatches to Mountain's
//! `Command::Executor::Trait`, then emits `sky://commands/executed` for the
//! renderer and notifies Cocoon `$acceptCommandExecuted` so
//! `vscode.commands.onDidExecuteCommand` fires in extensions.
//!
//! ## What it refuses
//!
//! - A missing or non-string command id: `"commands:execute requires string
//!   command_id as first argument"`; execution failures: `"commands:execute
//!   failed: …"`; emission/notification failures are ignored.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::Command::{Executor, Executor::Trait as _};

	let CommandID = M!(
		Arguments
			|> First
			|> Texted
			|> Require("commands:execute requires string command_id as first argument")
	)?
	.to_string();

	let CommandArgs:Vec<Value> = Arguments.into_iter().skip(1).collect();

	let Argument = M!(CommandArgs |> First |> Clone |> Default);

	dev_log!("ipc", "commands:execute id={}", CommandID);

	let Result = RunTime
		.Environment
		.ExecuteCommand(CommandID.clone(), Argument)
		.await
		.map_err(|Error| format!("commands:execute failed: {}", Error));

	let _ = RunTime.Environment.ApplicationHandle.emit(
		"sky://commands/executed",
		json!({ "command": CommandID, "arguments": CommandArgs }),
	);

	// Dual-emit to Cocoon via Vine so `vscode.commands.onDidExecuteCommand`
	// callbacks fire inside extensions running in the Node.js extension host.
	// The Tauri-emit above only reaches the renderer (Sky); Cocoon cannot
	// listen for `sky://*` events directly because there is no Tauri runtime
	// in Node. Cocoon's `Services/Handler/Notification/Handler.ts` maps
	// `$acceptCommandExecuted` → `Emitter.emit("commands.executed", payload)`
	// which the `Commands/Namespace.ts` `onDidExecuteCommand` subscriber
	// listens to. Fire-and-forget; failure is non-fatal (the Tauri-emit
	// already reached the renderer-side observers).
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"$acceptCommandExecuted".to_string(),
		json!({ "command": CommandID, "arguments": CommandArgs }),
	)
	.await;

	Result
}
