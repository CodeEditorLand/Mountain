//! # CreateEffectForRequest::Commands: the command methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `executeCommand`, `Command.Execute`,
//!   `Command.GetAll` and the MainThread command methods `registerCommand`,
//!   `unregisterCommand`, `getCommands` and `fireCommandActivationEvent`.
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
//! - Registers and unregisters commands in the Mountain registry and mirrors
//!   them to Sky on `sky://command/register` / `sky://command/unregister`.
//! - The `$acceptCommandExecuted` broadcast is best-effort: its notification
//!   result is discarded.
//! - This vanilla ext host has no `ExtHostCommands` proxy method for an
//!   executed-command event, so Cocoon's reverse bridge keeps
//!   `$acceptCommandExecuted` unmapped; only `$executeContributedCommand` and
//!   `$getContributedCommandMetadata` exist on the proxy.

/// Returns `true` when `MethodName` is one of the command methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Commands").contains(&MethodName)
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
			Params::StringAt,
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

/// One parsed command invocation: the command id/args plus the Cocoon
/// `ExtHostCommands` fallback shape the `VSCodeAPI/commands/executeCommand`
/// tile produced.
struct CommandInvocation {
	/// Command id to execute.
	CommandID:String,

	/// Arguments passed to the command.
	Args:Value,

	/// Cocoon proxy method used when Mountain's registry does not know the id.
	FallbackMethod:String,

	/// Parameters for the Cocoon fallback proxy.
	FallbackParams:Value,

	/// Timeout in milliseconds for the fallback proxy.
	FallbackTimeout:u64,
}

/// Extracts the command invocation from `Parameters` through the shared
/// `VSCodeAPI/commands/executeCommand` tile.
fn CommandInvocationOf(Parameters:&Value) -> CommandInvocation {
	let Params_JSON =
		serde_json::to_string(Parameters).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Dispatch(
		crate::VSCodeAPI::commands::executeCommand::SURFACE,
		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Parsed:Value =
		serde_json::from_str(&Instruction).unwrap_or(Value::Null);

	let CommandID =
		Parsed.get("command").and_then(Value::as_str).unwrap_or("").to_string();

	let Args = Parsed.get("args").cloned().unwrap_or(Value::Null);

	let Fallback = Parsed.get("fallback").cloned().unwrap_or(Value::Null);

	let FallbackMethod = Fallback
		.get("method")
		.and_then(Value::as_str)
		.unwrap_or("ExecuteContributedCommand")
		.to_string();

	let FallbackParams = Fallback
		.get("params")
		.cloned()
		.unwrap_or_else(|| json!([CommandID.clone(), Args.clone()]));

	let FallbackTimeout =
		Fallback.get("timeoutMs").and_then(Value::as_u64).unwrap_or(30_000);

	CommandInvocation {
		Args,

		CommandID,

		FallbackMethod,

		FallbackParams,

		FallbackTimeout,
	}
}

/// Executes one command through Mountain's executor and forwards to Cocoon's
/// `ExtHostCommands` only when the executor reports `CommandNotFound`.
async fn ExecuteCommandOrForward(
	run_time:&Arc<ApplicationRunTime>,

	Invocation:CommandInvocation,

	LogLabel:&str,
) -> Result<Value, String> {
	let command_executor:Arc<dyn Executor::Trait> =
		run_time.Environment.Require();

	let CommandID = Invocation.CommandID;

	let Args = Invocation.Args;

	match M!(command_executor.ExecuteCommand(CommandID.clone(), Args).await |> Text)
	{
		Err(E) if IsCommandNotFound(&E) => {
			dev_log!(
				"commands",
				"[{}] '{}' missing from Mountain registry; forwarding to \
				 Cocoon extension host.",
				LogLabel,
				CommandID
			);

			ProxyCocoon(
				run_time,
				Target::Enum::ExtHostCommands,
				&Invocation.FallbackMethod,
				Invocation.FallbackParams,
				Invocation.FallbackTimeout,
			)
			.await
		},

		Other => Other,
	}
}

/// Reads the command ids from a `$registerCommand` payload: an object (or the
/// first element of an array when it is an object) carrying `commands:
/// [{ id | commandId }]` or a single `id`/`commandId`, or a positional string
/// list.
fn RegisteredCommandIDsOf(Parameters:&Value) -> Vec<String> {
	let Object = match Parameters {
		Value::Array(Items) => {
			match Items.first() {
				Some(Value::Object(Object)) => Some(Object),

				_ => {
					return Items
						.iter()
						.filter_map(Value::as_str)
						.map(str::to_string)
						.collect();
				},
			}
		},

		Value::Object(Object) => Some(Object),

		_ => None,
	};

	let Some(Object) = Object else {
		return Vec::new();
	};

	match Object.get("commands").and_then(Value::as_array) {
		Some(List) => {
			List.iter()
				.filter_map(|Entry| {
					Entry
						.get("id")
						.or_else(|| Entry.get("commandId"))
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.collect()
		},

		None => {
			Object
				.get("id")
				.or_else(|| Object.get("commandId"))
				.and_then(Value::as_str)
				.map(|ID| vec![ID.to_string()])
				.unwrap_or_default()
		},
	}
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
				let Invocation = CommandInvocationOf(&Parameters);

				ExecuteCommandOrForward(&run_time, Invocation, "executeCommand")
					.await
			})
		},

		"Command.Execute" => {
			effect!(run_time, {
				let Invocation = CommandInvocationOf(&Parameters);

				// Capture before the move so the tier-gated dual-emit can
				// reuse them.
				let BroadcastID = Invocation.CommandID.clone();

				let BroadcastArgs = Invocation.Args.clone();

				let ExecResult = ExecuteCommandOrForward(
					&run_time,
					Invocation,
					"Command.Execute",
				)
				.await;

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

		"Command.GetAll" | "getCommands" => {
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

		// MainThreadCommandsShape.$registerCommand (Relay strips the `$`).
		// Registers the id as a Cocoon-proxied command and mirrors the
		// registration to Sky so the workbench palette sees it.
		"registerCommand" => {
			effect!(run_time, {
				let provider:Arc<dyn Executor::Trait> =
					run_time.Environment.Require();

				let Entries = RegisteredCommandIDsOf(&Parameters);

				for CommandID in Entries {
					M!(provider
						.RegisterCommand(
							"cocoon-main".to_string(),

							CommandID.clone(),
						)
						.await
						.map(|_| json!(null))
						|> Text)?;

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://command/register",
						json!({
							"commands": [{
								"commandId": CommandID,
								"id": CommandID,
								"kind": "command",
							}],
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadCommandsShape.$unregisterCommand.
		"unregisterCommand" => {
			effect!(run_time, {
				let provider:Arc<dyn Executor::Trait> =
					run_time.Environment.Require();

				let CommandID = match &Parameters {
					Value::Array(Items) => {
						Items
							.first()
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					Value::Object(Object) => {
						Object
							.get("id")
							.or_else(|| Object.get("commandId"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				if !CommandID.is_empty() {
					M!(provider
						.UnregisterCommand(
							"cocoon-main".to_string(),

							CommandID.clone(),
						)
						.await
						.map(|_| json!(null))
						|> Text)?;

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://command/unregister",
						json!({
							"commandId": CommandID,
							"id": CommandID,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadCommandsShape.$fireCommandActivationEvent: fire
		// `onCommand:<id>` so the contributing extension activates.
		"fireCommandActivationEvent" => {
			effect!(run_time, {
				let CommandID = StringAt(&Parameters, 0);

				if CommandID.is_empty() {
					return Ok(json!(null));
				}

				match crate::Vine::Client::SendRequest::Fn(
					"cocoon-main",
					"$activateByEvent".to_string(),
					json!({
						"activationEvent": format!("onCommand:{}", CommandID),
					}),
					30_000,
				)
				.await
				{
					Err(Error) => {
						dev_log!(
							"commands",
							"warn: [fireCommandActivationEvent] activation \
							 failed for '{}': {}",
							CommandID,
							Error
						);
					},

					Ok(_) => {},
				}

				Ok(json!(null))
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	#[test]
	fn RegisteredCommandIDsOf_Reads_Object_List_And_Positional_Strings() {
		assert_eq!(
			RegisteredCommandIDsOf(&json!({
				"commands": [{ "id": "a" }, { "commandId": "b" }],
			})),
			vec!["a".to_string(), "b".to_string()]
		);

		assert_eq!(
			RegisteredCommandIDsOf(&json!([{ "id": "only" }])),
			vec!["only".to_string()]
		);

		assert_eq!(
			RegisteredCommandIDsOf(&json!(["x", "y"])),
			vec!["x".to_string(), "y".to_string()]
		);

		assert!(RegisteredCommandIDsOf(&json!({})).is_empty());
	}
}
