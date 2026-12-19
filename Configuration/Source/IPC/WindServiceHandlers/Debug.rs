//! # Mountain::IPC::WindServiceHandlers::Debug: debug command router
//!
//! ## Contract
//!
//! - `route(ApplicationHandle, RunTime, command, Arguments) ->
//!   Option<Result<Value, String>>`: handles `debug:startDebugging`,
//!   `debug:addBreakpoints`, `debug:removeBreakpoints`, `debug:getBreakpoints`,
//!   `debug:stopDebugging` and `debug:getSessions`.
//! - `debug:startDebugging` runs the `Debug.Start` effect then forwards to
//!   Cocoon; `debug:addBreakpoints` and `debug:removeBreakpoints` update the
//!   debug state and emit `sky://debug/breakpointsChanged` before forwarding;
//!   `debug:getBreakpoints` answers from the local store; the stop and session
//!   commands forward to Cocoon.
//! - `MUST` forward to Cocoon with a 10 s timeout and answer `null` when Cocoon
//!   is disconnected or the RPC fails.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Effect build/run failures are logged, not returned.
//! - Non-array breakpoint arguments are ignored locally but still forwarded.
//!
//! Cohesive mechanism: ForwardToCocoon, BreakpointEntries and route share the
//! debug wire contract; splitting would separate breakpoint parsing from the
//! arms that store its entries.

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	IPC::WindServiceHandlers::Utilities::{
		CocoonPayload,
		JSONValueHelpers::{ArgStringOr, ArgVal},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Forwards a command and arguments to `cocoon-main`, answering `null` when
/// Cocoon is disconnected or the RPC fails.
async fn ForwardToCocoon(
	tag:&str,

	command:&str,

	arguments:Vec<Value>,
) -> Result<Value, String> {
	dev_log!("ipc", "{}: {} (→ Cocoon)", tag, command);

	let payload = CocoonPayload::Fn(arguments);

	if crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
		Ok(crate::Vine::Client::SendRequest::Fn(
			"cocoon-main",
			command.to_string(),
			payload,
			10_000,
		)
		.await
		.unwrap_or(Value::Null))
	} else {
		dev_log!(
			"ipc",
			"{}: Cocoon disconnected - returning Null fallback",
			tag
		);

		Ok(Value::Null)
	}
}

/// Parses a VS Code breakpoint list into Mountain's `BreakpointEntry`
/// records.
pub(crate) fn BreakpointEntries(
	RawBreakpoints:&[Value],
) -> Vec<crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry> {
	RawBreakpoints
		.iter()
		.filter_map(|Raw| {
			let ID = M!(Raw
				|> Key("id")
				|> Texted
				|> Map(str::to_string)
				|> Or_Else(|| M!(Raw
					|> Key("Id")
					|> Texted
					|> Map(str::to_string))))?;

			let Kind =
				M!(Alias_Text(Raw, "type", "kind", "source")).to_string();

			let URI = M!(Raw
				|> Key("uri")
				|> Texted
				|> Or_Else(|| M!(Raw
					|> Key("source")
					|> Child("uri")
					|> Texted))
				|> Default)
			.to_string();

			let Line = M!(Raw
				|> Key("lineNumber")
				|> Numbered
				|> Or_Else(|| M!(Raw
					|> Key("line")
					|> Numbered))
				|> Default);

			let Column = M!(Raw |> Key("column") |> Numbered);

			let Enabled = M!(Raw |> Key("enabled") |> Flagged |> Or(true));

			Some(
				crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry {
					column:Column,
					enabled:Enabled,
					id:ID,
					kind:Kind,
					line:Line,
					raw:Raw.clone(),
					uri:URI,
				},
			)
		})
		.collect()
}

/// Routes debug commands, returning `Some(result)` for handled commands and
/// `None` otherwise.
pub(crate) async fn route(
	ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		// `debug:startDebugging`: call DebugProvider::StartDebugging
		// (via the Debug.Start effect) to register the session and
		// optionally spawn the DAP adapter before forwarding to
		// Cocoon so vscode.debug extension listeners see a live
		// session.
		Store::Vocabulary::IPC::Debug_Start_Debugging => {
			let FolderURIStr = ArgStringOr(&Arguments, 0, "");

			let Config = ArgVal(&Arguments, 1);

			let DebugStartParams = json!([FolderURIStr, Config]);

			let StartEffect = crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::<tauri::Wry>(
				"Debug.Start",

				DebugStartParams,
			);

			match StartEffect {
				Some(EffectResult) => {
					match EffectResult {
						Ok(task) => {
							match task(RunTime.clone()).await {
								Err(e) => {
									dev_log!(
										"exthost",
										"warn: debug:startDebugging effect \
										 failed: {}",
										e
									);
								},

								Ok(_) => {},
							}
						},

						Err(e) => {
							dev_log!(
								"exthost",
								"warn: debug:startDebugging effect build \
								 error: {}",
								e
							);
						},
					}
				},

				None => {},
			}

			Some(ForwardToCocoon("debug", command, Arguments).await)
		},

		// `debug:addBreakpoints`: store parsed entries in ApplicationState
		// when any parse, emit sky://debug/breakpointsChanged for renderer
		// decorations, then forward to Cocoon for onDidChangeBreakpoints.
		Store::Vocabulary::IPC::Debug_Add_Breakpoints => {
			match Arguments.first() {
				Some(serde_json::Value::Array(RawBreakpoints)) => {
					let Entries = BreakpointEntries(RawBreakpoints);

					if !Entries.is_empty() {
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.AddBreakpoints(Entries);

						let _ = ApplicationHandle.emit(
							"sky://debug/breakpointsChanged",
							json!({
								"added": RawBreakpoints,
								"changed": [],
								"removed": [],
							}),
						);
					}
				},

				_ => {},
			}

			Some(ForwardToCocoon("debug", command, Arguments).await)
		},

		// `debug:getBreakpoints`: served from Mountain's local store;
		// no Cocoon round-trip needed.
		Store::Vocabulary::IPC::Debug_Get_Breakpoints => {
			let Bps = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.GetBreakpoints();

			Some(Ok(json!(Bps)))
		},

		// `debug:removeBreakpoints`: evict non-empty string ids from the
		// local store and emit the change event, then forward to Cocoon.
		Store::Vocabulary::IPC::Debug_Remove_Breakpoints => {
			match Arguments.first() {
				Some(serde_json::Value::Array(RawIDs)) => {
					let IDs:Vec<String> = RawIDs
						.iter()
						.filter_map(|V| V.as_str().map(str::to_string))
						.collect();

					if !IDs.is_empty() {
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.RemoveBreakpoints(&IDs);

						let _ = ApplicationHandle.emit(
							"sky://debug/breakpointsChanged",
							json!({
								"added": [],
								"changed": [],
								"removed": RawIDs,
							}),
						);
					}
				},

				_ => {},
			}

			Some(ForwardToCocoon("debug", command, Arguments).await)
		},

		Store::Vocabulary::IPC::Debug_Stop_Debugging
		| Store::Vocabulary::IPC::Debug_Get_Sessions => {
			Some(ForwardToCocoon("debug", command, Arguments).await)
		},

		_ => None,
	}
}
