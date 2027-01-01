//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Commands::Execute: command execution
//!
//! ## Contract
//!
//! - `Fn(RunTime:Arc<ApplicationRunTime>, Arguments:Vec<Value>) ->
//!   Result<Value, String>`: delegates the command id to the
//!   `VSCodeAPI/commands/executeCommand` tile
//!   (`VSCodeAPI::commands::executeCommand::Resolve(&args_json)`), executes it
//!   with every post-id argument as its argument array, emits
//!   `sky://commands/executed` to the renderer, notifies Cocoon
//!   `$acceptCommandExecuted`, and returns the command result.
//! - `MUST` emit and notify after a successful execution with `{ "arguments":
//!   <remaining args>, "command": <id> }` (mechanism: `?` early return on
//!   execution error).
//! - The renderer emit goes through `IPC::SkyEmit::LogSkyEmit` (logged, and
//!   counted with a bounded gap under `ReactorBestEffort`). The Cocoon
//!   notification is submitted to the bounded best-effort proactor under
//!   `ReactorBestEffort` (non-accepted outcomes logged with detail and kind);
//!   with the feature off the original awaited `SendNotification::Fn` call is
//!   preserved.
//! - Refuses a missing or non-string command id with `"commands:execute
//!   requires string command_id as first argument"` (mechanism: explicit
//!   refusal before the tile call).
//! - Decodes the tile instruction through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; a malformed, empty or boundary-rejected
//!   instruction becomes `null` (explicit typed default policy), preserving the
//!   previous `unwrap_or(Value::Null)` fallback.
//! - Refuses execution failures with `"commands:execute failed: <error>"`
//!   (mechanism: `Result` / `Context`).
//!
//! ## Limits
//!
//! - Does not surface renderer emit or Cocoon notification failures to the
//!   caller: the emit result is logged/accounted by `LogSkyEmit` and the Cocoon
//!   notification outcome is recorded by the best-effort proactor under
//!   `ReactorBestEffort` (or ignored with the feature off).
//! - Passes the post-id arguments as one JSON array (`Value::Array`); a
//!   single-argument call therefore reaches `ExecuteCommand` as a one-element
//!   array rather than the bare value. Callers that need the positional scalar
//!   shape use the MainThread positional form.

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

	let CommandID = match Arguments.first().and_then(Value::as_str) {
		Some(Text) => {
			{
				let Limit = Hosted::Boundary::Limit::Default();

				let Eliminated:Value = Hosted::Boundary::Decode::Fn(
					&crate::Tile::Layer::Dispatch::Fn(
						crate::VSCodeAPI::commands::executeCommand::Contract::SURFACE::Const,

						&serde_json::to_string(&Arguments)
							.unwrap_or_else(|_| "[]".to_string()),
					)
					.unwrap_or_else(|_| "{}".to_string()),

					&Limit,
				)
				.unwrap_or(Value::Null);

				Eliminated
			}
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

	// Forward every post-id argument as one positional array. The provider
	// (and the native handler contracts) understand the array shape, so
	// multi-argument calls such as `setContext` keep their full argument list.
	let Argument = Value::Array(CommandArgs.clone());

	dev_log!("ipc", "commands:execute id={}", CommandID);

	let Result = M!(RunTime
		.Environment
		.ExecuteCommand(CommandID.clone(), Argument)
		.await
		|> Context("commands:execute failed"));

	let _ = crate::IPC::SkyEmit::LogSkyEmit(
		&RunTime.Environment.ApplicationHandle,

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
	let CocoonPayload =
		json!({ "arguments": CommandArgs, "command": CommandID });

	#[cfg(feature = "ReactorBestEffort")]
	crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
		"cocoon-main",

		"$acceptCommandExecuted",

		CocoonPayload,
	);

	#[cfg(not(feature = "ReactorBestEffort"))]
	let _ = Vine::Client::Dispatch::SendNotification::Fn(
		"cocoon-main".to_string(),

		"$acceptCommandExecuted".to_string(),

		CocoonPayload,
	)
	.await;

	use Common::Command::{Executor, Executor::CommandExecutor as _};

	Result
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
