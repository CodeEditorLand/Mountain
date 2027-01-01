//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::CreateEffect: command effect constructor
//!
//! ## Contract
//!
//! - `Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect, String>>`:
//!   builds the effect for `executeCommand`, `Command.Execute`,
//!   `Command.GetAll`, `getCommands`, `registerCommand`, `unregisterCommand`
//!   and `fireCommandActivationEvent`.
//! - `MUST` forward to Cocoon's `ExtHostCommands` `ExecuteContributedCommand`
//!   only when the executor reports `CommandNotFound`; other execution errors
//!   pass through unchanged.
//! - `Command.Execute` MUST send `$acceptCommandExecuted` to `cocoon-main` only
//!   when `TierCommandEventBroadcast` is `"On"` (default `"Off"`).
//!
//! ## Limits
//!
//! - Registers and unregisters commands in the Mountain registry and mirrors
//!   them to Sky on `sky://command/register` / `sky://command/unregister`.
//! - The `$acceptCommandExecuted` broadcast is best-effort: its notification
//!   result is discarded.

/// Builds the command effect for `MethodName`, or returns `None` for a method
/// this module does not handle.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when execution fails with an error
/// other than `CommandNotFound`, when the Cocoon forward fails, or when
/// `GetAllCommands` fails.
pub fn Fn<R: Runtime>(
	MethodName: &str,

	Parameters: Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"executeCommand" => {
			effect!(run_time, {
				let Invocation =
					super::Invocation::CommandInvocationOf::Fn(&Parameters);

				super::Invocation::ExecuteCommandOrForward::Fn(
					&run_time,
					Invocation,
					"executeCommand",
				)
				.await
			})
		},

		"Command.Execute" => {
			effect!(run_time, {
				let Invocation =
					super::Invocation::CommandInvocationOf::Fn(&Parameters);

				// Capture before the move so the tier-gated dual-emit can
				// reuse them.
				let BroadcastID = Invocation.CommandID.clone();

				let BroadcastArgs = Invocation.Args.clone();

				let ExecResult =
					super::Invocation::ExecuteCommandOrForward::Fn(
						&run_time,
						Invocation,
						"Command.Execute",
					)
					.await;

				// `vscode.commands.onDidExecuteCommand` symmetry. The
				// renderer-originated `commands:execute` Tauri-IPC arm
				// (see WindServiceHandlers/Dispatch/Commands/Execute.rs)
				// already dual-emits `$acceptCommandExecuted`. This arm is hit
				// when an extension running in the Node.js host calls
				// `vscode.commands.executeCommand(...)` and the command
				// is NOT locally registered in Cocoon - the call goes
				// through Mountain's gRPC `Command.Execute` arm instead.
				//
				// Off by default because every executeCommand from the
				// extension host adds an extra Vine notification roundtrip.
				// Flip `TierCommandEventBroadcast=On` to enable. This is a
				// build-only input
				// (`Hosted::Environment::Registry::Scope::Baked`) baked into
				// the generated environment snapshot; the runtime environment
				// wins over the baked value, and the decision is cached once
				// per process: this arm is entered for every extension-host
				// `Command.Execute`.
				static BroadcastEnabled: std::sync::LazyLock<bool> =
					std::sync::LazyLock::new(|| {
						crate::LandFixTier::Baked
							.Resolve("TierCommandEventBroadcast")
							.as_deref()
							== Some("On")
					});

				if *BroadcastEnabled {
					#[cfg(feature = "ReactorBestEffort")]
					{
						crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
							"cocoon-main",

							&("$acceptCommandExecuted".to_string()),

							json!({
							"command": BroadcastID,
							"arguments": [BroadcastArgs],
							}),
						);
					}

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),
							"$acceptCommandExecuted".to_string(),
							json!({
							"command": BroadcastID,
							"arguments": [BroadcastArgs],
							}),
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",
									"warn: [SkyEmit] Cocoon notification failed: {:?}",
									Error
								);
							},
						}
					}
				}

				ExecResult
			})
		},

		"Command.GetAll" | "getCommands" => {
			effect!(run_time, {
				let provider: Arc<dyn Executor::CommandExecutor> =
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
				let provider: Arc<dyn Executor::CommandExecutor> =
					run_time.Environment.Require();

				let Entries = super::Registration::RegisteredCommandIDsOf::Fn(
					&Parameters,
				);

				for CommandID in Entries {
					M!(provider
						.RegisterCommand(
							"cocoon-main".to_string(),

							CommandID.clone(),
						)
						.await
						.map(|_| json!(null))
						|> Text)?;

					super::Registration::EmitRegisteredCommand::Fn(
						&run_time.Environment.ApplicationHandle,
						&CommandID,
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Commands",
					),
				)
			})
		},

		// MainThreadCommandsShape.$unregisterCommand.
		"unregisterCommand" => {
			effect!(run_time, {
				let provider: Arc<dyn Executor::CommandExecutor> =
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
							.or_else(|| Object.get("commandID"))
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

					super::Registration::EmitUnregisteredCommand::Fn(
						&run_time.Environment.ApplicationHandle,
						&CommandID,
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Commands",
					),
				)
			})
		},

		// MainThreadCommandsShape.$fireCommandActivationEvent: fire
		// `onCommand:<id>` so the contributing extension activates.
		"fireCommandActivationEvent" => {
			effect!(run_time, {
				let CommandID = StringAt(&Parameters, 0);

				if CommandID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::DiscardReasonRow::New(
							"Effect:Commands",
						),
					);
				}

				// Upstream `ExtHostCommands` calls
				// `$fireCommandActivationEvent` fire-and-forget and does not
				// await activation. Awaiting the Cocoon round-trip here made
				// the Mountain gRPC handler hold the relay response for up to
				// 30 s while the extension host was busy activating (the
				// TypeScript extension's command registrations), which starved
				// `initializeExtensionStorage` behind it and failed TS/JS
				// activation at the 5 s relay timeout. Spawn the activation
				// request and answer immediately.
				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						match Vine::Client::Dispatch::SendRequest::Fn(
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
									"warn: [fireCommandActivationEvent] \
								 activation failed for '{}': {}",
									CommandID,
									Error
								);
							},

							Ok(_) => {},
						}
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Effect:Commands",
					),
				)
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	#[test]
	fn RegisteredCommandIDsOf_Reads_Object_List_And_Positional_Strings() {
		assert_eq!(
			super::super::Registration::RegisteredCommandIDsOf::Fn(&json!({
				"commands": [{ "id": "a" }, { "commandID": "b" }],
			})),
			vec!["a".to_string(), "b".to_string()]
		);

		assert_eq!(
			super::super::Registration::RegisteredCommandIDsOf::Fn(
				&json!([{ "id": "only" }])
			),
			vec!["only".to_string()]
		);

		assert_eq!(
			super::super::Registration::RegisteredCommandIDsOf::Fn(&json!([
				"x", "y"
			])),
			vec!["x".to_string(), "y".to_string()]
		);

		assert!(
			super::super::Registration::RegisteredCommandIDsOf::Fn(&json!({}))
				.is_empty()
		);
	}

	use serde_json::json;

	use super::*;
}

use std::sync::Arc;

use Common::{
	Command::{Executor, Executor::CommandExecutor as _},
	Environment::Requires::EnvironmentRequires as _,
};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::Text::StringAt::Fn as StringAt,
		MappedEffectType::MappedEffect::MappedEffectTypeMappedEffect as MappedEffect,
	},
	dev_log,
};
