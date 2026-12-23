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
//!   `sky://debug/consoleAppend` with `{ sessionId, category, output }`. It
//!   also records the message in `Feature.Debug` (active stack item for
//!   `stopped`/`stackTrace`/`continued`, console lines for `output`) and
//!   forwards non-standard DAP events to Cocoon as
//!   `ExtHostDebugService.$acceptDebugSessionCustomEvent`.
//! - `Debug.Start` MUST treat an empty folder URI as `None` and default the
//!   configuration to `{ "type": "node" }`.
//! - MainThread debug-service methods register through `Common::Debug::Trait`
//!   (`registerDebugConfigurationProvider`,
//!   `registerDebugAdapterDescriptorFactory`), start/stop through
//!   `startDebugging`/`stopDebugging`, forward DAP commands through
//!   `customDebugAdapterRequest`, emit `sky://debug/dap-message` for
//!   `acceptDAMessage` and `sky://debug/consoleAppend` for `appendDebugConsole`
//!   (recording the line in the active session's console buffer in
//!   `Feature.Debug`). `registerBreakpoints` flattens the source/ sourceMulti
//!   DTOs into `Feature.Debug.Breakpoints` and emits
//!   `sky://debug/addBreakpoints` with one record per breakpoint carrying its
//!   `id`, `type`/`kind` (`source`, `function` or `data`), `uri`, 0-based
//!   `line`/`character`, 1-based `lineNumber`/`column` and the `location` range
//!   (function records add `functionName`, data records add `label`/
//!   `dataId`/`canPersist`/`accessType`/`accessTypes`). `unregisterBreakpoints`
//!   removes only the referenced ids and emits `sky://debug/removeBreakpoints`
//!   with the same record shape for every removed source, function or data
//!   breakpoint (source records always carry `uri` + `line`/`column` so Sky can
//!   match URI + line + column, and every record preserves its `id`). The
//!   breakpoint lifecycle is `BreakpointsAdded` (register) ->
//!   `BreakpointsRemoved` (unregister); the invariant is that only the
//!   breakpoints whose ids appear in the unregister call are removed and
//!   emitted, leaving every other breakpoint in the same file untouched.
//!   `getDebugProtocolBreakpoint` reads the stored payload.
//!   `acceptDAError`/`acceptDAExit` write to `sky://debug/consoleAppend`, and
//!   session names/cached markers, debug types, visualizers and visualizer
//!   trees are recorded in `ApplicationState.Feature.MainThread.Services`.
//!   `setDebugSessionName` also forwards the rename to the owning sidecar as
//!   `ExtHostDebugService$acceptDebugSessionNameChanged(sessionDto, name)` (the
//!   compiled `mainThreadDebugService.js` calls it from
//!   `session.onDidChangeName`), using the session's stored debug type and
//!   sidecar from `Feature.Debug`. An unknown session is refused with an
//!   explicit error and no rename is recorded or forwarded. Provider
//!   unregistration notifications remove the matching handle from `DebugState`
//!   and are acknowledged. `registerDebugConfigurationProvider` also records
//!   the provider's `hasProvide` / `hasResolve` / `hasResolve2` capability
//!   flags in `DebugState` so `StartDebugging` can invoke
//!   `$resolveDebugConfigurationWithSubstitutedVariables` only when the
//!   provider implements it. `acceptDAMessage`, `acceptDAError` and
//!   `acceptDAExit` translate an inline adapter's numeric handle into its
//!   owning session id through `DebugState.GetDebugSessionIDByAdapterHandle`
//!   before emitting (and `acceptDAMessage` also resolves the owning sidecar
//!   from the session entry), falling back to the raw handle text and
//!   `cocoon-main` for unknown adapters. `acceptDAMessage`, `acceptDAError` and
//!   `acceptDAExit` also record the forwarded message/line in `Feature.Debug`
//!   (active stack item and per-session console buffer); `acceptDAMessage` and
//!   `debug.dap-response` fan custom DAP events out to Cocoon.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not spawn or own debug adapter sessions; the debug provider owns
//!   session execution state. It mirrors the active stack item and console
//!   lines that arrive through the inline-adapter/effect channels, and the
//!   spawned/connected adapter readers call the same `ObserveDapMessage`
//!   observer directly (so both paths share the mirror).
//! - `acceptDAExit` auto-unregisters the inline adapter's session, clears its
//!   adapter handle, emits `sky://debug/sessionEnd` and notifies the owning
//!   sidecar `$acceptDebugSessionTerminated`; spawned/connected adapter readers
//!   do the same through `DebugProvider::HandleAdapterExit`.
//! - Does not report `debug.dap-response` emit failures.
//! - Does not emit active stack-item focus: Sky's `InstallDebug` subscribes to
//!   the workbench debug view model and sends `debug.focusStackFrame` through
//!   Cocoon's reverse bridge to `ExtHostDebugService.$acceptStackFrameFocus`.

/// Returns `true` when `MethodName` is one of the four debug methods.
pub fn Matches(MethodName:&str) -> bool {
	crate::EffectClaims::Claims("Debug").contains(&MethodName)
}

use std::sync::Arc;

use Common::{
	Debug,
	Debug::Trait as _,
	Environment::Requires::Trait as _,
	IPC::Provider::Trait as _,
};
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

/// Reads a URI-shaped value (bare string or `UriComponents` object) into its
/// string form. Component objects without `external`/`value` are reassembled
/// as `scheme://authority/path?query#fragment` (mirroring `URI.toString()`,
/// including the `file://` form when the authority is empty) so Sky can parse
/// the URI and match breakpoints by URI.
fn URIText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(Text) = Object
				.get("external")
				.or_else(|| Object.get("value"))
				.and_then(Value::as_str)
			{
				return Text.to_string();
			}

			if let (Some(Scheme), Some(Path)) = (
				Object.get("scheme").and_then(Value::as_str),
				Object.get("path").and_then(Value::as_str),
			) {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Query =
					Object.get("query").and_then(Value::as_str).unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!("{}:", Scheme);

				if !Authority.is_empty() || Scheme == "file" {
					Text.push_str("//");
				}

				Text.push_str(Authority);

				Text.push_str(Path);

				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}

				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}

				return Text;
			}

			Object.get("path").and_then(Value::as_str).unwrap_or("").to_string()
		},

		_ => String::new(),
	}
}

/// Reads a handle-ish value (string, number or object) into its string form.
fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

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

				crate::Environment::DebugProvider::ObserveDapMessage(
					&run_time.Environment,
					&session_id,
					&message,
				)
				.await;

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

				let has_provide =
					Parameters.get(2).and_then(Value::as_bool).unwrap_or(false);

				let has_resolve =
					Parameters.get(3).and_then(Value::as_bool).unwrap_or(false);

				let has_resolve2 =
					Parameters.get(4).and_then(Value::as_bool).unwrap_or(false);

				match provider
					.RegisterDebugConfigurationProvider(
						debug_type.clone(),
						provider_handle,
						"cocoon-main".to_string(),
					)
					.await
				{
					Ok(_) => {
						if let Err(Error) = run_time
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.SetDebugConfigurationProviderCapabilities(
								&debug_type,
								has_provide,
								has_resolve,
								has_resolve2,
							) {
							dev_log!(
								"debug",
								"warn: [registerDebugConfigurationProvider] \
								 capability record failed for '{}': {}",
								debug_type,
								Error
							);
						}

						Ok(json!(null))
					},

					Err(Error) => {
						Err(format!(
							"registerDebugConfigurationProvider failed: {:?}",
							Error
						))
					},
				}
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
		// breakpointId): return the stored breakpoint payload registered by
		// `registerBreakpoints`, or null when the id is unknown.
		"getDebugProtocolBreakpoint" => {
			effect!(run_time, {
				let BreakpointID = StringAt(&Parameters, 1);

				if BreakpointID.is_empty() {
					return Ok(json!(null));
				}

				let Stored = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.Breakpoints
					.read(&BreakpointID, |_, Entry| Entry.raw.clone());

				Ok(Stored.unwrap_or(Value::Null))
			})
		},

		// MainThreadDebugServiceShape.$appendDebugConsole(value): forward the
		// line to the renderer's debug console.
		"appendDebugConsole" => {
			effect!(run_time, {
				let value = StringAt(&Parameters, 0);

				let SessionID = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetActiveDebugSessionID()
					.unwrap_or_default();

				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AppendDebugConsole(&SessionID, "console", &value);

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

				let HandleText = KeyText(&Handle);

				let SessionID = HandleText
					.parse::<u32>()
					.ok()
					.and_then(|Handle| {
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.GetDebugSessionIDByAdapterHandle(Handle)
					})
					.unwrap_or(HandleText);

				let SidecarID = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetDebugSession(&SessionID)
					.map(|Entry| Entry.SideCarIdentifier)
					.unwrap_or_else(|| "cocoon-main".to_string());

				crate::Environment::DebugProvider::ObserveDapMessage(
					&run_time.Environment,
					&SessionID,
					&message,
				)
				.await;

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://debug/dap-message",
					json!({
						"sessionId": SessionID,
						"sidecarId": SidecarID,
						"message": message,
					}),
				);

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$registerBreakpoints(dtos): flatten the
		// source/sourceMulti DTOs into BreakpointEntry records in
		// `Feature.Debug.Breakpoints`, then forward the breakpoints to Sky's
		// debug view model as records carrying id, type, uri, 0-based
		// line/character, 1-based lineNumber/column and (for function/data)
		// the identifying fields.
		"registerBreakpoints" => {
			effect!(run_time, {
				let DTOs = Parameters
					.get(0)
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				let mut Entries:Vec<
					crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry,
				> = Vec::new();

				let mut SkyBreakpoints:Vec<Value> = Vec::new();

				for DTO in DTOs {
					let Kind = DTO
						.get("type")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					if let Some(Lines) =
						DTO.get("lines").and_then(Value::as_array)
					{
						let URIValue =
							DTO.get("uri").cloned().unwrap_or(Value::Null);

						let URIText_ = URIText(&URIValue);

						for Line in Lines {
							let ID = Line
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							if ID.is_empty() {
								continue;
							}

							let LineNumber = Line
								.get("line")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							let Character = Line
								.get("character")
								.and_then(Value::as_u64)
								.unwrap_or(0);

							let Enabled = Line
								.get("enabled")
								.and_then(Value::as_bool)
								.unwrap_or(true);

							Entries.push(
								crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry {
									id:ID.clone(),
									kind:"source".to_string(),
									uri:URIText_.clone(),
									line:LineNumber + 1,
									column:Some(Character + 1),
									enabled:Enabled,
									raw:Line.clone(),
								},
							);

							SkyBreakpoints.push(json!({
								"character": Character,
								"column": Character + 1,
								"condition": Line.get("condition").cloned().unwrap_or(Value::Null),
								"enabled": Enabled,
								"hitCondition": Line.get("hitCondition").cloned().unwrap_or(Value::Null),
								"id": ID,
								"kind": "source",
								"line": LineNumber,
								"lineNumber": LineNumber + 1,
								"location": {
									"range": {
										"end": { "character": Character, "line": LineNumber },
										"start": { "character": Character, "line": LineNumber },
									},
									"uri": URIText_.clone(),
								},
								"logMessage": Line.get("logMessage").cloned().unwrap_or(Value::Null),
								"mode": Line.get("mode").cloned().unwrap_or(Value::Null),
								"type": "source",
								"uri": URIText_,
							}));
						}
					} else if let Some(ID) =
						DTO.get("id").and_then(Value::as_str)
					{
						if ID.is_empty() {
							continue;
						}

						let Enabled = DTO
							.get("enabled")
							.and_then(Value::as_bool)
							.unwrap_or(true);

						let SkyType = if Kind.eq_ignore_ascii_case("data")
							|| DTO.get("dataId").is_some()
							|| DTO.get("src").is_some()
						{
							"data".to_string()
						} else if Kind.eq_ignore_ascii_case("function")
							|| DTO.get("functionName").is_some()
							|| DTO.get("name").is_some()
						{
							"function".to_string()
						} else {
							Kind.clone()
						};

						Entries.push(
							crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry {
								id:ID.to_string(),
								kind:Kind.clone(),
								uri:String::new(),
								line:0,
								column:None,
								enabled:Enabled,
								raw:DTO.clone(),
							},
						);

						let mut SkyBreakpoint = json!({
							"condition": DTO.get("condition").cloned().unwrap_or(Value::Null),
							"enabled": Enabled,
							"hitCondition": DTO.get("hitCondition").cloned().unwrap_or(Value::Null),
							"id": ID,
							"kind": Kind.clone(),
							"logMessage": DTO.get("logMessage").cloned().unwrap_or(Value::Null),
							"mode": DTO.get("mode").cloned().unwrap_or(Value::Null),
							"type": SkyType.clone(),
						});

						if SkyType == "function" {
							SkyBreakpoint["functionName"] = DTO
								.get("functionName")
								.or_else(|| DTO.get("name"))
								.cloned()
								.unwrap_or(Value::Null);
						} else if SkyType == "data" {
							SkyBreakpoint["label"] = DTO
								.get("label")
								.or_else(|| DTO.get("description"))
								.cloned()
								.unwrap_or(Value::Null);

							SkyBreakpoint["dataId"] = DTO
								.get("dataId")
								.or_else(|| {
									DTO.get("src")
										.and_then(|Src| Src.get("dataId"))
								})
								.cloned()
								.unwrap_or(Value::Null);

							for Key in
								["canPersist", "accessType", "accessTypes"]
							{
								if let Some(Field) = DTO.get(Key) {
									SkyBreakpoint[Key] = Field.clone();
								}
							}
						}

						SkyBreakpoints.push(SkyBreakpoint);
					}
				}

				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AddBreakpoints(Entries);

				if !SkyBreakpoints.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://debug/addBreakpoints",
						Value::Array(SkyBreakpoints),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$unregisterBreakpoints(ids, fids, dids):
		// drop only the referenced breakpoints and tell Sky which records
		// were removed, each with id + type + uri + line/column (source) or
		// function/data identifying fields.
		"unregisterBreakpoints" => {
			effect!(run_time, {
				let mut IDs:Vec<String> = Vec::new();

				for Index in 0..3 {
					if let Some(Array) =
						Parameters.get(Index).and_then(Value::as_array)
					{
						for Item in Array {
							IDs.push(KeyText(Item));
						}
					}
				}

				IDs.retain(|ID| !ID.is_empty());

				let Breakpoints = &run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.Breakpoints;

				let mut Removed:Vec<Value> = Vec::new();

				for ID in &IDs {
					if let Some(Entry) =
						Breakpoints.read(ID, |_, Entry| Entry.clone())
					{
						let Kind =
							if Entry.kind.eq_ignore_ascii_case("function") {
								"function"
							} else if Entry.kind.eq_ignore_ascii_case("data") {
								"data"
							} else {
								"source"
							};

						if Kind == "source" && Entry.uri.is_empty() {
							continue;
						}

						let mut Record = json!({
							"enabled": Entry.enabled,
							"id": Entry.id,
							"kind": Kind,
							"type": Kind,
						});

						for Key in
							["condition", "hitCondition", "logMessage", "mode"]
						{
							if let Some(Field) = Entry.raw.get(Key) {
								if !Field.is_null() {
									Record[Key] = Field.clone();
								}
							}
						}

						if Kind == "source" {
							let ZeroLine = Entry.line.saturating_sub(1);

							let Column = Entry.column.unwrap_or(1);

							let ZeroCharacter = Column.saturating_sub(1);

							Record["character"] = json!(ZeroCharacter);

							Record["column"] = json!(Column);

							Record["line"] = json!(ZeroLine);

							Record["lineNumber"] = json!(Entry.line);

							Record["location"] = json!({
								"range": {
									"end": { "character": ZeroCharacter, "line": ZeroLine },
									"start": { "character": ZeroCharacter, "line": ZeroLine },
								},
								"uri": Entry.uri.clone(),
							});

							Record["uri"] = json!(Entry.uri);
						} else if Kind == "function" {
							Record["functionName"] = Entry
								.raw
								.get("functionName")
								.or_else(|| Entry.raw.get("name"))
								.cloned()
								.unwrap_or(Value::Null);
						} else {
							Record["label"] = Entry
								.raw
								.get("label")
								.or_else(|| Entry.raw.get("description"))
								.cloned()
								.unwrap_or(Value::Null);

							Record["dataId"] = Entry
								.raw
								.get("dataId")
								.or_else(|| {
									Entry
										.raw
										.get("src")
										.and_then(|Src| Src.get("dataId"))
								})
								.cloned()
								.unwrap_or(Value::Null);

							for Key in
								["canPersist", "accessType", "accessTypes"]
							{
								if let Some(Field) = Entry.raw.get(Key) {
									Record[Key] = Field.clone();
								}
							}
						}

						Removed.push(Record);
					}
				}

				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.RemoveBreakpoints(&IDs);

				if !Removed.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://debug/removeBreakpoints",
						Value::Array(Removed),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$acceptDAError(handle, name, message,
		// stack): surface the adapter error in the debug console.
		"acceptDAError" => {
			effect!(run_time, {
				let SessionID =
					KeyText(&Parameters.get(0).cloned().unwrap_or(Value::Null));

				let SessionID = SessionID
					.parse::<u32>()
					.ok()
					.and_then(|Handle| {
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.GetDebugSessionIDByAdapterHandle(Handle)
					})
					.unwrap_or(SessionID);

				let Name = StringAt(&Parameters, 1);

				let Message = StringAt(&Parameters, 2);

				let Stack = StringAt(&Parameters, 3);

				let Output = if Stack.is_empty() {
					format!("{}: {}", Name, Message)
				} else {
					format!("{}: {}\n{}", Name, Message, Stack)
				};

				run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.AppendDebugConsole(&SessionID, "stderr", &Output);

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://debug/consoleAppend",
					json!({
						"category": "stderr",
						"output": Output,
						"sessionId": SessionID,
					}),
				);

				dev_log!(
					"debug",
					"warn: [acceptDAError] session={} {}: {}",
					SessionID,
					Name,
					Message
				);

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$acceptDAExit(handle, code, signal):
		// report the adapter exit in the debug console.
		"acceptDAExit" => {
			effect!(run_time, {
				let SessionID =
					KeyText(&Parameters.get(0).cloned().unwrap_or(Value::Null));

				let SessionID = SessionID
					.parse::<u32>()
					.ok()
					.and_then(|Handle| {
						run_time
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.GetDebugSessionIDByAdapterHandle(Handle)
					})
					.unwrap_or(SessionID);

				let Code = Parameters
					.get(1)
					.and_then(Value::as_i64)
					.map(|Code| Code.to_string())
					.unwrap_or_else(|| "unknown".to_string());

				let Signal = StringAt(&Parameters, 2);

				let Output = if Signal.is_empty() {
					format!("Debug adapter exited with code {}", Code)
				} else {
					format!(
						"Debug adapter exited with code {} (signal {})",
						Code, Signal
					)
				};

				{
					let Debug =
						&run_time.Environment.ApplicationState.Feature.Debug;

					Debug.AppendDebugConsole(&SessionID, "console", &Output);

					let FocusedSession =
						Debug.GetActiveStackItem().and_then(|Item| {
							Item.get("sessionId")
								.and_then(Value::as_str)
								.map(str::to_string)
						});

					if FocusedSession.as_deref() == Some(SessionID.as_str()) {
						Debug.SetActiveStackItem(None);
					}
				}

				let _ = run_time.Environment.ApplicationHandle.emit(
					"sky://debug/consoleAppend",
					json!({
						"category": "console",
						"output": Output,
						"sessionId": SessionID,
					}),
				);

				// An inline adapter exit ends the session: unregister it, tell
				// Sky and notify the owning sidecar that it terminated.
				if let Some(Entry) = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetDebugSession(&SessionID)
				{
					let Sidecar = Entry.SideCarIdentifier.clone();

					let Dto = json!({
						"id": SessionID,
						"type": Entry.DebugType,
					});

					let _ = run_time
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID);

					let _ = run_time
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugAdapterHandle(&SessionID);

					let _ = run_time.Environment.ApplicationHandle.emit(
						"sky://debug/sessionEnd",
						json!({ "sessionId": SessionID }),
					);

					let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
						run_time.Environment.Require();

					let _ = IPCProvider
						.SendNotificationToSideCar(
							Sidecar,
							format!(
								"{}$acceptDebugSessionTerminated",

								Common::IPC::DTO::Target::Enum::ExtHostDebugService
									.GetTargetPrefix()
							),
							json!([Dto]),
						)
						.await;
				}

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$setDebugSessionName(id, name).
		"setDebugSessionName" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = StringAt(&Parameters, 0);

				let Name = StringAt(&Parameters, 1);

				if !SessionID.is_empty() {
					// Forward the rename to the ext host so
					// `DebugSession.onDidChangeName` and
					// `debug.activeDebugSession.name` stay current. Compiled
					// `mainThreadDebugService.js` sends
					// `$acceptDebugSessionNameChanged(sessionDto, name)`; the
					// ext host resolves the session by the DTO's `id`/`type`.
					let Some(Session) = run_time
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.GetDebugSession(&SessionID)
					else {
						return Err(format!(
							"Unknown debug session '{}'; cannot rename it",
							SessionID
						));
					};

					State.DebugSessions.Merge(
						SessionID.clone(),
						json!({
							"name": Name,
							"renamedAt": NowMillis(),
							"sessionId": SessionID,
						}),
					);

					let Sidecar = Session.SideCarIdentifier.clone();

					let DTO = json!({
						"id": SessionID,
						"name": Name,
						"type": Session.DebugType,
					});

					let IPCProvider:Arc<dyn Common::IPC::Provider::Trait> =
						run_time.Environment.Require();

					let _ = IPCProvider
						.SendNotificationToSideCar(
							Sidecar,
							format!(
								"{}$acceptDebugSessionNameChanged",

								Common::IPC::DTO::Target::Enum::ExtHostDebugService
									.GetTargetPrefix()
							),
							json!([DTO, Name]),
						)
						.await;
				}

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$sessionCached(id).
		"sessionCached" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = StringAt(&Parameters, 0);

				if !SessionID.is_empty() {
					State.DebugSessions.Merge(
						SessionID.clone(),
						json!({
							"cached": true,
							"cachedAt": NowMillis(),
							"sessionId": SessionID,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$registerDebugTypes(types).
		"registerDebugTypes" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Types =
					Parameters.get(0).cloned().unwrap_or_else(|| json!([]));

				State.DebugTypes.Insert("types".to_string(), Types);

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$registerDebugVisualizer(extensionId, id)
		// / $unregisterDebugVisualizer(extensionId, id).
		"registerDebugVisualizer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = StringAt(&Parameters, 0);

				let ID = StringAt(&Parameters, 1);

				if !ExtensionID.is_empty() && !ID.is_empty() {
					State.DebugVisualizers.Insert(
						format!("{}/{}", ExtensionID, ID),
						json!({
							"extensionId": ExtensionID,
							"id": ID,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterDebugVisualizer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = StringAt(&Parameters, 0);

				let ID = StringAt(&Parameters, 1);

				State
					.DebugVisualizers
					.Remove(&format!("{}/{}", ExtensionID, ID));

				Ok(json!(null))
			})
		},

		// MainThreadDebugServiceShape.$registerDebugVisualizerTree(key,
		// editable) / $unregisterDebugVisualizerTree(key).
		"registerDebugVisualizerTree" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Key = StringAt(&Parameters, 0);

				if !Key.is_empty() {
					State.DebugVisualizerTrees.Insert(
						Key.clone(),
						json!({
							"editItem": Parameters
								.get(1)
								.and_then(Value::as_bool)
								.unwrap_or(false),
							"key": Key,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterDebugVisualizerTree" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				State.DebugVisualizerTrees.Remove(&StringAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		// Remaining MainThreadDebugServiceShape registrations have no
		// Mountain-side registry to update; acknowledge so the extension
		// host does not treat them as unimplemented.
		"unregisterDebugAdapterDescriptorFactory" => {
			effect!(run_time, {
				let Handle =
					KeyText(&Parameters.get(0).cloned().unwrap_or(Value::Null))
						.parse::<u32>()
						.unwrap_or(0);

				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.UnregisterDebugAdapterDescriptorFactoryByHandle(Handle);

				Ok(json!(null))
			})
		},

		"unregisterDebugConfigurationProvider" => {
			effect!(run_time, {
				let Handle =
					KeyText(&Parameters.get(0).cloned().unwrap_or(Value::Null))
						.parse::<u32>()
						.unwrap_or(0);

				let _ = run_time
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.UnregisterDebugConfigurationProviderByHandle(Handle);

				Ok(json!(null))
			})
		},

		_ => None,
	}
}
