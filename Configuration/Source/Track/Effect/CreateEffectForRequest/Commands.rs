//! # CreateEffectForRequest::Commands: the command methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `executeCommand`, `Command.Execute`
//!   and `Command.GetAll`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `MUST` forward to Cocoon's `ExtHostCommands` `ExecuteContributedCommand`
//!   only when the executor reports `CommandNotFound`; other execution errors
//!   pass through unchanged.
//! - `Command.Execute` MUST send `$acceptCommandExecuted` to `cocoon-main` only
//!   when `TierCommandEventBroadcast` is `"On"` (default `"Off"`).
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not register commands; it only executes and lists them.
//! - The `$acceptCommandExecuted` broadcast is best-effort: its notification
//!   result is discarded.

/// Returns `true` when `MethodName` is `executeCommand`, `Command.Execute` or
/// `Command.GetAll`.
pub fn Matches(MethodName:&str) -> bool {
	match MethodName {
		"executeCommand" | "Command.Execute" | "Command.GetAll" => true,

		_ => false,
	}
}

use std::sync::Arc;

use Common::{
	Command::{Executor, Executor::Trait as _},
	Environment::Requires::Trait as _,
	IPC::DTO::Target,
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::{
			Params::{StringAt, ValAt},
			Proxy::ProxyCocoon,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// True when the stringified `Error::Common::Enum::CommandNotFound` shape is
/// seen - the registry dead-end where the command id is unknown to Mountain.
/// Other execution errors (handler threw, IPC failure) MUST NOT trigger the
/// Cocoon fallback: the command was found and already ran.
fn IsCommandNotFound(Error:&str) -> bool {
	Error.starts_with("Command '") && Error.ends_with("' not found")
}

/// Builds the command effect for `MethodName`, or returns `None` for a method
/// this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when execution fails with an error
/// other than `CommandNotFound`, when the Cocoon forward fails, or when
/// `GetAllCommands` fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"executeCommand" => {
			effect!(run_time, {
				let command_executor:Arc<dyn Executor::Trait> =
					run_time.Environment.Require();

				let (command_id, args) = match Parameters.as_object() {
					Some(Object) => {
						let ID =
							M!(Alias_Owned(Object, "command", "commandId", ""));

						let A = M!(Object
							|> Key("args")
							|> Clone
							|> Or(M!(Object |> Key("arguments") |> Clone |> Null)));

						(ID, A)
					},

					None => {
						let ID = StringAt(&Parameters, 0);

						let A = ValAt(&Parameters, 1);

						(ID, A)
					},
				};

				let FallbackID = command_id.clone();

				let FallbackArgs = args.clone();

				match M!(command_executor.ExecuteCommand(command_id, args).await |> Text)
				{
					Err(E) if IsCommandNotFound(&E) => {
						dev_log!(
							"commands",
							"[executeCommand] '{}' missing from Mountain \
							 registry; forwarding to Cocoon extension host.",
							FallbackID
						);

						ProxyCocoon(
							&run_time,
							Target::Enum::ExtHostCommands,
							"ExecuteContributedCommand",
							json!([FallbackID, FallbackArgs]),
							30_000,
						)
						.await
					},

					Other => Other,
				}
			})
		},

		"Command.Execute" => {
			effect!(run_time, {
				let command_executor:Arc<dyn Executor::Trait> =
					run_time.Environment.Require();

				let command_id = StringAt(&Parameters, 0);

				let args = ValAt(&Parameters, 1);

				// Capture before the move so the tier-gated dual-emit can
				// reuse them. The executor consumes both by value.
				let BroadcastID = command_id.clone();

				let BroadcastArgs = args.clone();

				let ExecResult = M!(command_executor.ExecuteCommand(command_id, args).await |> Text);

				// Palette-invoked extension commands: when the id never made
				// it into Mountain's registry (lost/raced `registerCommand`
				// notification and no `onCommand:` activation event), forward
				// to the Cocoon extension host over the same proxied-RPC
				// method `CommandProvider` uses for registered Proxied
				// commands, instead of dead-ending with CommandNotFound.
				let ExecResult = match ExecResult {
					Err(E) if IsCommandNotFound(&E) => {
						dev_log!(
							"commands",
							"[Command.Execute] '{}' missing from Mountain \
							 registry; forwarding to Cocoon extension host.",
							BroadcastID
						);

						ProxyCocoon(
							&run_time,
							Target::Enum::ExtHostCommands,
							"ExecuteContributedCommand",
							json!([BroadcastID.clone(), BroadcastArgs.clone()]),
							30_000,
						)
						.await
					},

					Other => Other,
				};

				// `vscode.commands.onDidExecuteCommand` symmetry. The
				// renderer-originated `commands:execute` Tauri-IPC arm
				// (see WindServiceHandlers/Commands/Execute.rs) already
				// dual-emits `$acceptCommandExecuted`. This arm is hit
				// when an extension running in the Node.js host calls
				// `vscode.commands.executeCommand(...)` and the command
				// is NOT locally registered in Cocoon - the call goes
				// through Mountain's gRPC `Command.Execute` arm instead.
				//
				// Off by default because every executeCommand from the
				// extension host adds an extra Vine notification roundtrip.
				// Flip `TierCommandEventBroadcast=On` to enable.
				let BroadcastEnabled = std::env::var(
					"TierCommandEventBroadcast",
				)
				.unwrap_or_else(|_| {
					env!("TierCommandEventBroadcast", "Off").to_string()
				});

				if BroadcastEnabled == "On" {
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$acceptCommandExecuted".to_string(),
						json!({
							"command": BroadcastID,
							"arguments": [BroadcastArgs],
						}),
					)
					.await;
				}

				ExecResult
			})
		},

		"Command.GetAll" => {
			effect!(run_time, {
				let provider:Arc<dyn Executor::Trait> =
					run_time.Environment.Require();

				M!(provider
					.GetAllCommands()
					.await
					.map(|cmds| json!(cmds))
					|> Text)
			})
		},

		_ => None,
	}
}
