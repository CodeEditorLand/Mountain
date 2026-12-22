//! # CreateEffectForRequest::Debug: the debugger methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for `debug.dap-response`, `Debug.Start`,
//!   `Debug.Stop`, `Debug.RegisterConfigurationProvider` and the MainThread
//!   debug-service methods (`startDebugging`, `stopDebugging`,
//!   `customDebugAdapterRequest`, `registerDebugConfigurationProvider`,
//!   `registerDebugAdapterDescriptorFactory`, `getDebugProtocolBreakpoint`,
//!   `registerBreakpoints`, `unregisterBreakpoints`, the `acceptDA*` events and
//!   the debug-visualizer/console registrations).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `debug.dap-response` MUST require a non-empty `sessionId` and emit
//!   `sky://debug/dap-message` to the renderer; the emit result is ignored.
//!   When the forwarded message is a DAP `output` event it also emits
//!   `sky://debug/consoleAppend` with `{ sessionId, category, output }`.
//! - `Debug.Start` MUST treat an empty folder URI as `None` and default the
//!   configuration to `{ "type": "node" }`.
//! - MainThread debug-service methods register through `Common::Debug::Trait`
//!   (`registerDebugConfigurationProvider`,
//!   `registerDebugAdapterDescriptorFactory`), start/stop through
//!   `startDebugging`/`stopDebugging`, forward DAP commands through
//!   `customDebugAdapterRequest`, emit `sky://debug/dap-message` for
//!   `acceptDAMessage` and `sky://debug/consoleAppend` for
//!   `appendDebugConsole`; the remaining visualizer/breakpoint registrations
//!   are acknowledged.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not track debug sessions or adapters; the provider owns that state.
//! - Does not report `debug.dap-response` emit failures.
//! - Does not emit active stack-item focus: Sky's `InstallDebug` subscribes to
//!   the workbench debug view model and sends `debug.focusStackFrame` through
//!   Cocoon's reverse bridge to `ExtHostDebugService.$acceptStackFrameFocus`.

/// Returns `true` when `MethodName` is one of the four debug methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Debug").contains(&MethodName)
}

use std::sync::Arc;

use Common::{Debug, Debug::Trait as _, Environment::Requires::Trait as _};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};
use url::Url;

use crate::{
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{
			I64AtOr,
			StrAt,
			StringAt,
			StringAtOr,
		},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// Builds the debug effect for `MethodName`, or returns `None` for a method
/// this module does not handle.
///
/// # Errors
///
/// Returns `Err(String)` when `debug.dap-response` has no `sessionId`, or
/// when the debug provider's start, register or stop call fails.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// Cocoon's `Debug/Namespace.ts:63` sends `debug.dap-response` as a
		// fire-and-forget notification carrying a DAP response message
		// emitted by an inline-implementation adapter (one that runs
		// inside the extension host, not as a spawned process). Forward
		// to the renderer via `sky://debug/dap-message` so the workbench's
		// RawDebugSession sequencer can correlate it against the pending
		// request by `request_seq`. Payload: `{ sessionID, message }`.
		"debug.dap-response" => {
			effect!(run_time, {
				let session_id = M!(Parameters |> Key("sessionId") |> Texted |> Or("") |> Genic);

				if session_id.is_empty() {
					return Err("debug.dap-response: missing 'sessionId' \
					            field"
						.to_string());
				}

				let message = M!(Parameters |> Key("message") |> Clone |> Null);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://debug/dap-message",
					json!({
						"sessionId": session_id,
						"sidecarId": "cocoon-main",
						"message": message,
					}),
				);

				if message.get("event").and_then(Value::as_str)
					== Some("output")
				{
					let OutputBody = message.get("body");

					let Category = OutputBody
						.and_then(|Body| Body.get("category"))
						.and_then(Value::as_str)
						.unwrap_or("console");

					let Output = OutputBody
						.and_then(|Body| Body.get("output"))
						.and_then(Value::as_str)
						.unwrap_or("");

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://debug/consoleAppend",
						json!({
							"sessionId": session_id,
							"category": Category,
							"output": Output,
						}),
					);
				}

				Store::Discard::Ack(Store::Discard::Reason::New("Effect:Debug"))
			})
		},

		"Debug.Start" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let folder_uri_str = StrAt(&Parameters, 0);

				let folder_uri = if folder_uri_str.is_empty() {
					None
				} else {
					Url::parse(folder_uri_str).ok()
				};

				let configuration = Parameters
					.get(1)
					.cloned()
					.unwrap_or_else(|| json!({ "type": "node" }));

				M!(provider
					.StartDebugging(folder_uri, configuration)
					.await
					.map(|session_id| json!(session_id))
					|> Text)
			})
		},

		"Debug.RegisterConfigurationProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let debug_type = StringAtOr(&Parameters, 0, "node");

				let provider_handle = I64AtOr(&Parameters, 1, 1) as u32;

				let sidecar_id = StringAtOr(&Parameters, 2, "cocoon-main");

				M!(provider
					.RegisterDebugConfigurationProvider(
						debug_type,

						provider_handle,

						sidecar_id,
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		"Debug.Stop" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let SessionID = StringAt(&Parameters, 0);

				M!(provider
					.StopDebugging(SessionID)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$registerDebugConfigurationProvider(type,
		// triggerKind, hasProvideMethod, hasResolveMethod, hasResolve2Method,
		// handle, extensionId): register under the extension-host handle.
		"registerDebugConfigurationProvider" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let debug_type = StringAtOr(&Parameters, 0, "node");

				let provider_handle = I64AtOr(&Parameters, 5, 0) as u32;

				M!(provider
					.RegisterDebugConfigurationProvider(
						debug_type,

						provider_handle,

						"cocoon-main".to_string(),
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$registerDebugAdapterDescriptorFactory(
		// type, handle).
		"registerDebugAdapterDescriptorFactory" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let debug_type = StringAtOr(&Parameters, 0, "node");

				let factory_handle = I64AtOr(&Parameters, 1, 0) as u32;

				M!(provider
					.RegisterDebugAdapterDescriptorFactory(
						debug_type,

						factory_handle,

						"cocoon-main".to_string(),
					)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$startDebugging(folder, nameOrConfig,
		// options): start through the debug provider and report whether a
		// session was created.
		"startDebugging" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let FolderText = match Parameters.get(0) {
					Some(Value::String(Text)) => Text.clone(),

					Some(Value::Object(Object)) => {
						Object
							.get("external")
							.or_else(|| Object.get("value"))
							.or_else(|| Object.get("path"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				let folder_uri = match FolderText.is_empty() {
					true => None,

					false => Url::parse(&FolderText).ok(),
				};

				let configuration = match Parameters.get(1) {
					Some(Value::String(Name)) => json!({ "name": Name }),

					Some(Value::Object(_)) => {
						Parameters.get(1).cloned().unwrap_or_else(|| json!({}))
					},

					_ => json!({}),
				};

				match provider.StartDebugging(folder_uri, configuration).await {
					Ok(_) => Ok(json!(true)),

					Err(Error) => {
						dev_log!(
							"debug",
							"warn: [startDebugging] failed: {:?}",
							Error
						);

						Ok(json!(false))
					},
				}
			})
		},

		// MainThreadDebugServiceShape.$stopDebugging(sessionId).
		"stopDebugging" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let session_id = StringAt(&Parameters, 0);

				if session_id.is_empty() {
					return Ok(json!(null));
				}

				M!(provider
					.StopDebugging(session_id)
					.await
					.map(|_| json!(null))
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$customDebugAdapterRequest(id, command,
		// args): forward the DAP command to the running session.
		"customDebugAdapterRequest" => {
			effect!(run_time, {
				let provider:Arc<dyn Debug::Trait> =
					run_time.Environment.Require();

				let session_id = StringAt(&Parameters, 0);

				let command = StringAt(&Parameters, 1);

				let arguments =
					Parameters.get(2).cloned().unwrap_or(Value::Null);

				M!(provider
					.SendCommand(session_id, command, arguments)
					.await
					|> Text)
			})
		},

		// MainThreadDebugServiceShape.$getDebugProtocolBreakpoint(id,
		// breakpointId): no DAP breakpoint cache in Mountain.
		"getDebugProtocolBreakpoint" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		// MainThreadDebugServiceShape.$appendDebugConsole(value): forward the
		// line to the renderer's debug console.
		"appendDebugConsole" => {
			effect!(run_time, {
				let value = StringAt(&Parameters, 0);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://debug/consoleAppend",
					json!({
						"sessionId": "",
						"category": "console",
						"output": value,
					}),
				);

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$acceptDAMessage(handle, message):
		// fan the adapter message to the renderer's DAP sequencer.
		"acceptDAMessage" => {
			effect!(run_time, {
				let Handle = Parameters.get(0).cloned().unwrap_or(Value::Null);

				let message = Parameters.get(1).cloned().unwrap_or(Value::Null);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://debug/dap-message",
					json!({
						"sessionId": Handle,
						"sidecarId": "cocoon-main",
						"message": message,
					}),
				);

				Ok(json!(null))
			})
		},

		// Remaining MainThreadDebugServiceShape registrations and events have
		// no Mountain-side registry to update; acknowledge so the extension
		// host does not treat them as unimplemented.
		"acceptDAError"
		| "acceptDAExit"
		| "registerBreakpoints"
		| "registerDebugTypes"
		| "registerDebugVisualizer"
		| "registerDebugVisualizerTree"
		| "sessionCached"
		| "setDebugSessionName"
		| "unregisterBreakpoints"
		| "unregisterDebugAdapterDescriptorFactory"
		| "unregisterDebugConfigurationProvider"
		| "unregisterDebugVisualizer"
		| "unregisterDebugVisualizerTree" => {
			effect!(_run_time, { Ok(json!(null)) })
		},

		_ => None,
	}
}
