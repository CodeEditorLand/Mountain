//! # CreateEffectForRequest::Debug: the debugger methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true only for `debug.dap-response`,
//!   `Debug.Start`, `Debug.Stop` and `Debug.RegisterConfigurationProvider`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each of those methods.
//! - `debug.dap-response` MUST require a non-empty `sessionId` and emit
//!   `sky://debug/dap-message` to the renderer; the emit result is ignored.
//!   When the forwarded message is a DAP `output` event it also emits
//!   `sky://debug/consoleAppend` with `{ sessionId, category, output }`.
//! - `Debug.Start` MUST treat an empty folder URI as `None` and default the
//!   configuration to `{ "type": "node" }`.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not track debug sessions or adapters; the provider owns that state.
//! - Does not report `debug.dap-response` emit failures.

/// Returns `true` when `MethodName` is one of the four debug methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Debug").contains(&MethodName)
}

use std::sync::Arc;

use Common::{Debug, Debug::Trait as _, Environment::Requires::Trait as _};
use serde_json::{Value, json};
use tauri::{Emitter, Runtime};
use url::Url;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{
		I64AtOr,
		StrAt,
		StringAt,
		StringAtOr,
	},
	MappedEffectType::MappedEffect,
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

		_ => None,
	}
}
