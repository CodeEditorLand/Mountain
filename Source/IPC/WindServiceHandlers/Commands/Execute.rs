//! Wire method: `commands:execute`.
//! Dispatches to Mountain's `Command::Executor::Trait` and emits
//! `sky://commands/executed` for `vscode.commands.onDidExecuteCommand`.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use CommonLibrary::Command::Executor;
	use CommonLibrary::Command::Executor::Trait as _;

	let CommandID = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or_else(|| {
			"commands:execute requires string command_id as first argument"
				.to_string()
		})?
		.to_string();

	let CommandArgs:Vec<Value> = Arguments.into_iter().skip(1).collect();

	let Argument = CommandArgs.first().cloned().unwrap_or(Value::Null);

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
