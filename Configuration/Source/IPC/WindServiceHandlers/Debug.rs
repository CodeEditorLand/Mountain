//! # LibraryMountain::IPC::WindServiceHandlers::Debug: debug command router
//!
//! ## Contract
//!
//! - `route(_ApplicationHandle, RunTime, command, Arguments) ->
//!   Option<Result<Value, String>>`: handles `debug:startDebugging`,
//!   `debug:addBreakpoints`, `debug:removeBreakpoints`, `debug:getBreakpoints`,
//!   `debug:stopDebugging`, `debug:getSessions`, `debug:breakpoints`,
//!   `debug:activeDebugSession`, `debug:activeDebugConsole`,
//!   `debug:activeStackItem`, `debug:asDebugSourceUri`, the Grove dot
//!   registration/lifecycle methods (`debug.startDebugging`,
//!   `debug.stopDebugging`, `debug.registerDebugConfigurationProvider`,
//!   `debug.registerDebugAdapterDescriptorFactory`,
//!   `debug.registerDebugAdapterTrackerFactory` and their unregister spellings)
//!   and the `debug.onDid*` subscriptions.
//! - `debug:startDebugging` runs the `Debug.Start` effect then forwards to
//!   Cocoon; `debug.addBreakpoints` and `debug:removeBreakpoints` delegate to
//!   `Debug::Trait` (one shared breakpoint store and fan-out path);
//!   `debug:getBreakpoints` and `debug:breakpoints` answer from the provider;
//!   active-session/stack/console queries answer from the provider state; the
//!   dot registration methods register through `Debug::Trait` or the debug
//!   state; `debug:stopDebugging` runs `Debug.Stop` then forwards to Cocoon;
//!   `debug:getSessions` answers from the provider with a Cocoon fallback only
//!   when Mountain tracks no session.
//! - The colon start/stop/session fallback and unclaimed debug wires forward to
//!   Cocoon with a 10 s timeout and answer `null` when Cocoon is disconnected
//!   or the RPC fails.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Colon effect build/run failures are logged and the command still relays;
//!   dot start/stop return the effect error.
//! - Non-array breakpoint arguments are ignored locally and not forwarded.
//! - `debug:asDebugSourceUri` handles `path` and `sourceReference` sources;
//!   other DAP source fields are passed through as-is.
//!
//! Cohesive mechanism: ForwardToCocoon, BreakpointEntries and route share the
//! debug wire contract; splitting would separate breakpoint parsing from the
//! arms that store its entries.

use std::sync::Arc;

use serde_json::{Value, json};
use Common::Debug::Trait as _;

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

		Store::Discard::Ack(Store::Discard::Reason::New(
			"WindServiceHandlers:Debug",
		))
	}
}

/// Reads a numeric handle from a number, numeric string or `{ handle }`
/// wrapper.
fn HandleOf(Value:&Value) -> Option<u32> {
	match Value {
		Value::Number(Number) => {
			Number.as_u64().and_then(|Raw| {
				(Raw <= u64::from(u32::MAX)).then_some(Raw as u32)
			})
		},

		Value::String(Text) => Text.parse::<u32>().ok(),

		Value::Object(Map) => {
			Map.get("handle").and_then(|Inner| HandleOf(Inner))
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::{HandleOf, PayloadHandle, PayloadText, SourceURI};

	/// Object and positional payloads yield their handles and text fields.
	#[test]
	fn ReadsDebugPayloads() {
		let Object = vec![json!({
			"handle": 4,
			"sessionId": "session-a",
			"type": "node",
		})];

		assert_eq!(PayloadHandle(&Object, "handle", 1), Some(4));

		assert_eq!(PayloadText(&Object, "sessionId", 0), "session-a");

		assert_eq!(PayloadText(&Object, "type", 0), "node");

		let Positional = vec![json!("node"), json!(8)];

		assert_eq!(PayloadHandle(&Positional, "handle", 1), Some(8));

		assert_eq!(PayloadText(&Positional, "type", 0), "node");

		assert_eq!(HandleOf(&json!(9)), Some(9));

		assert_eq!(HandleOf(&json!("10")), Some(10));

		assert_eq!(HandleOf(&json!({ "handle": 11 })), Some(11));
	}

	/// A DAP source resolves to a file URI or a sourceReference URI.
	#[test]
	fn BuildsDebugSourceUris() {
		let Source = json!({ "name": "main.ts", "path": "C:\\work\\main.ts" });

		let FileUri = SourceURI(&Source, "");

		assert!(
			FileUri.as_str().is_some_and(|Text| {
				Text.starts_with("file://") && Text.contains("main.ts")
			}),
			"file source resolves: {FileUri}"
		);

		let Reference =
			SourceURI(&json!({ "sourceReference": 3 }), "session-a");

		assert_eq!(
			Reference,
			json!("debug:sourceReference?sourceReference=3&session=session-a")
		);

		assert_eq!(SourceURI(&json!({ "name": "none" }), ""), json!(null));
	}
}

/// Reads a named field from the first object payload, falling back to the
/// positional argument at `Position`.
fn PayloadValue(
	Arguments:&[Value],

	Name:&str,

	Position:usize,
) -> Option<Value> {
	Arguments
		.first()
		.and_then(|First| First.get(Name).cloned())
		.or_else(|| Arguments.get(Position).cloned())
}

/// Reads a text payload field from either an object payload or a positional
/// argument.
fn PayloadText(Arguments:&[Value], Name:&str, Position:usize) -> String {
	match PayloadValue(Arguments, Name, Position) {
		Some(Value::String(Text)) => Text,

		Some(Value::Object(Map)) => {
			Map.get("value").and_then(Value::as_str).unwrap_or("").to_string()
		},

		Some(Value::Number(Number)) => Number.to_string(),

		_ => String::new(),
	}
}

/// Reads a numeric handle payload field from either an object payload or a
/// positional argument.
fn PayloadHandle(Arguments:&[Value], Name:&str, Position:usize) -> Option<u32> {
	PayloadValue(Arguments, Name, Position).and_then(|Value| HandleOf(&Value))
}

/// Converts a DAP `Source` into the URI string returned by
/// `debug:asDebugSourceUri`.
fn SourceURI(Source:&Value, SessionID:&str) -> Value {
	let SourceReference =
		Source.get("sourceReference").and_then(Value::as_u64).unwrap_or(0);

	if SourceReference > 0 {
		let Session = match SessionID.is_empty() {
			true => String::new(),

			false => format!("&session={}", SessionID),
		};

		return json!(format!(
			"debug:sourceReference?sourceReference={}{}",
			SourceReference, Session
		));
	}

	let Some(Path) = Source
		.get("path")
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
	else {
		return Value::Null;
	};

	if Path.contains("://") {
		return json!(Path);
	}

	match url::Url::from_file_path(Path) {
		Ok(Url) => json!(Url.as_str()),

		Err(_) => json!(format!("file://{}", Path.replace('\\', "/"))),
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

			Some(
				crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry {
					column:M!(Raw |> Key("column") |> Numbered),
					enabled:M!(Raw |> Key("enabled") |> Flagged |> Or(true)),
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
	_ApplicationHandle:tauri::AppHandle,

	RunTime:Arc<ApplicationRunTime>,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		// `debug:startDebugging` / Grove `debug.startDebugging`: run the
		// shared Debug.Start effect (session registration and optional DAP
		// adapter spawn). The colon wire still relays to Cocoon; the Grove
		// dot wire is answered natively.
		Store::Vocabulary::IPC::Debug_Start_Debugging
		| "debug.startDebugging" => {
			let IsRelay =
				command == Store::Vocabulary::IPC::Debug_Start_Debugging;

			let (Folder, Config) = if IsRelay {
				(ArgStringOr(&Arguments, 0, ""), ArgVal(&Arguments, 1))
			} else {
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let Config = Payload
					.get("config")
					.or_else(|| Payload.get("configuration"))
					.cloned()
					.or_else(|| Arguments.get(1).cloned())
					.or_else(|| {
						let LooksLikeConfig = Payload.get("type").is_some()
							|| Payload.get("request").is_some()
							|| Payload.get("name").is_some();

						LooksLikeConfig.then(|| Payload.clone())
					})
					.unwrap_or_else(|| json!({ "type": "node" }));

				let Folder = Payload
					.get("folderUri")
					.or_else(|| Payload.get("folder"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				(Folder, Config)
			};

			let Outcome = match crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::<tauri::Wry>(
				"Debug.Start",

				json!([Folder, Config]),
			) {
				Some(Ok(task)) => task(RunTime.clone()).await,

				Some(Err(Error)) => Err(Error),

				None => Err(
					"debug:startDebugging: Debug.Start effect unavailable"
						.to_string(),
				),
			};

			if IsRelay {
				if let Err(Error) = &Outcome {
					dev_log!(
						"exthost",
						"warn: debug:startDebugging effect failed: {}",
						Error
					);
				}

				Some(ForwardToCocoon("debug", command, Arguments).await)
			} else {
				Some(Outcome.map(|_| json!(true)))
			}
		},

		// `debug:stopDebugging` / Grove `debug.stopDebugging`: run the shared
		// Debug.Stop effect (DAP disconnect, session teardown, Cocoon
		// termination notice). The colon wire still relays to Cocoon.
		Store::Vocabulary::IPC::Debug_Stop_Debugging
		| "debug.stopDebugging" => {
			let IsRelay =
				command == Store::Vocabulary::IPC::Debug_Stop_Debugging;

			let SessionID = if IsRelay {
				ArgStringOr(&Arguments, 0, "")
			} else {
				let Primary = PayloadText(&Arguments, "sessionId", 0);

				if Primary.is_empty() {
					let Alt = PayloadText(&Arguments, "id", 0);

					if Alt.is_empty() {
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Debug
							.GetActiveDebugSessionID()
							.unwrap_or_default()
					} else {
						Alt
					}
				} else {
					Primary
				}
			};

			let Outcome = match crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::<tauri::Wry>(
				"Debug.Stop",

				json!([SessionID]),
			) {
				Some(Ok(task)) => task(RunTime.clone()).await,

				Some(Err(Error)) => Err(Error),

				None => Err(
					"debug:stopDebugging: Debug.Stop effect unavailable"
						.to_string(),
				),
			};

			if IsRelay {
				if let Err(Error) = &Outcome {
					dev_log!(
						"exthost",
						"warn: debug:stopDebugging effect failed: {}",
						Error
					);
				}

				Some(ForwardToCocoon("debug", command, Arguments).await)
			} else {
				Some(Outcome.map(|_| json!(null)))
			}
		},

		// `debug:addBreakpoints`: delegate to the debug provider so the one
		// store, normalized delta and Cocoon `$onDidChangeBreakpoints` fan-out
		// are shared with the Track/Common path.
		Store::Vocabulary::IPC::Debug_Add_Breakpoints => {
			let Breakpoints = Arguments
				.first()
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			if Breakpoints.is_empty() {
				return Some(Store::Discard::Ack(Store::Discard::Reason::New(
					"Debug:AddBreakpoints:Empty",
				)));
			}

			Some(
				RunTime
					.Environment
					.AddBreakpoints(Breakpoints)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("debug:addBreakpoints: {:?}", Error)
					}),
			)
		},

		// `debug:getBreakpoints` / Grove `debug:breakpoints`: served from the
		// debug provider's local store; no Cocoon round-trip.
		Store::Vocabulary::IPC::Debug_Get_Breakpoints | "debug:breakpoints" => {
			Some(
				RunTime
					.Environment
					.GetBreakpoints()
					.await
					.map(|Breakpoints| json!(Breakpoints))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		// `debug:removeBreakpoints`: delegate to the provider (id strings,
		// objects and normalized removal records all share one parser).
		Store::Vocabulary::IPC::Debug_Remove_Breakpoints => {
			let Breakpoints = Arguments
				.first()
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			if Breakpoints.is_empty() {
				return Some(Store::Discard::Ack(Store::Discard::Reason::New(
					"Debug:RemoveBreakpoints:Empty",
				)));
			}

			Some(
				RunTime
					.Environment
					.RemoveBreakpoints(Breakpoints)
					.await
					.map(|_| json!(null))
					.map_err(|Error| {
						format!("debug:removeBreakpoints: {:?}", Error)
					}),
			)
		},

		// Active-session, stack-item and console queries answer from the
		// provider state.
		"debug:activeDebugSession" => {
			Some(
				RunTime
					.Environment
					.GetActiveDebugSession()
					.await
					.map(|Session| Session.unwrap_or(Value::Null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		"debug:activeDebugConsole" => {
			Some(
				RunTime
					.Environment
					.GetActiveDebugConsole()
					.await
					.map(|Console| Console.unwrap_or(Value::Null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		"debug:activeStackItem" => {
			Some(
				RunTime
					.Environment
					.GetActiveStackItem()
					.await
					.map(|Item| Item.unwrap_or(Value::Null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		// `debug:asDebugSourceUri(source, session?)`: resolve a DAP Source to
		// a `file:` or `debug:sourceReference` URI.
		"debug:asDebugSourceUri" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Source = Payload
				.get("source")
				.filter(|Inner| Inner.is_object())
				.cloned()
				.unwrap_or(Payload);

			let SessionID = Arguments
				.first()
				.and_then(|First| {
					First.get("sessionId").or_else(|| First.get("session"))
				})
				.and_then(Value::as_str)
				.map(str::to_string)
				.or_else(|| {
					Arguments.get(1).and_then(Value::as_str).map(str::to_string)
				})
				.unwrap_or_default();

			Some(Ok(SourceURI(&Source, &SessionID)))
		},

		// `debug:getSessions`: provider sessions when Mountain tracks any;
		// otherwise relay to Cocoon for extension-host-owned sessions.
		Store::Vocabulary::IPC::Debug_Get_Sessions => {
			match RunTime.Environment.GetDebugSessions().await {
				Ok(Sessions) if !Sessions.is_empty() => {
					Some(Ok(json!(Sessions)))
				},

				_ => Some(ForwardToCocoon("debug", command, Arguments).await),
			}
		},

		// Grove dot registration lifecycle: share the same Debug::Trait
		// registration paths as the MainThread effects.
		"debug.registerDebugConfigurationProvider" => {
			let DebugType = PayloadText(&Arguments, "type", 0);

			let Some(Handle) = PayloadHandle(&Arguments, "handle", 1) else {
				return Some(Err(
					"debug.registerDebugConfigurationProvider: missing handle"
						.to_string(),
				));
			};

			let Sidecar = {
				let Value = PayloadText(&Arguments, "sidecar", 3);

				if Value.is_empty() { "cocoon-main".to_string() } else { Value }
			};

			Some(
				RunTime
					.Environment
					.RegisterDebugConfigurationProvider(
						DebugType, Handle, Sidecar,
					)
					.await
					.map(|_| json!(null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		"debug.unregisterDebugConfigurationProvider" => {
			let Some(Handle) = PayloadHandle(&Arguments, "handle", 0) else {
				return Some(Err(
					"debug.unregisterDebugConfigurationProvider: missing \
					 handle"
						.to_string(),
				));
			};

			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.UnregisterDebugConfigurationProviderByHandle(Handle);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Debug:UnregisterConfigurationProvider",
			)))
		},

		"debug.registerDebugAdapterDescriptorFactory" => {
			let DebugType = PayloadText(&Arguments, "type", 0);

			let Some(Handle) = PayloadHandle(&Arguments, "handle", 1) else {
				return Some(Err(
					"debug.registerDebugAdapterDescriptorFactory: missing \
					 handle"
						.to_string(),
				));
			};

			let Sidecar = {
				let Value = PayloadText(&Arguments, "sidecar", 3);

				if Value.is_empty() { "cocoon-main".to_string() } else { Value }
			};

			Some(
				RunTime
					.Environment
					.RegisterDebugAdapterDescriptorFactory(
						DebugType, Handle, Sidecar,
					)
					.await
					.map(|_| json!(null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		"debug.unregisterDebugAdapterDescriptorFactory" => {
			let Some(Handle) = PayloadHandle(&Arguments, "handle", 0) else {
				return Some(Err(
					"debug.unregisterDebugAdapterDescriptorFactory: missing \
					 handle"
						.to_string(),
				));
			};

			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.UnregisterDebugAdapterDescriptorFactoryByHandle(Handle);

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Debug:UnregisterDescriptorFactory",
			)))
		},

		"debug.registerDebugAdapterTrackerFactory" => {
			let DebugType = PayloadText(&Arguments, "type", 0);

			let Some(Handle) = PayloadHandle(&Arguments, "handle", 1) else {
				return Some(Err(
					"debug.registerDebugAdapterTrackerFactory: missing \
					 handle"
						.to_string(),
				));
			};

			let Sidecar = {
				let Value = PayloadText(&Arguments, "sidecar", 3);

				if Value.is_empty() { "cocoon-main".to_string() } else { Value }
			};

			Some(
				RunTime
					.Environment
					.RegisterDebugAdapterTrackerFactory(
						DebugType, Handle, Sidecar,
					)
					.await
					.map(|_| json!(null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		"debug.unregisterDebugAdapterTrackerFactory" => {
			let Some(Handle) = PayloadHandle(&Arguments, "handle", 0) else {
				return Some(Err(
					"debug.unregisterDebugAdapterTrackerFactory: missing \
					 handle"
						.to_string(),
				));
			};

			let State = &RunTime
				.Environment
				.ApplicationState
				.Feature
				.MainThread
				.Services;

			for Key in State.DebugTrackerFactories.Keys() {
				let Matches = Key
					.rsplit_once(':')
					.and_then(|(_, Tail)| Tail.parse::<u32>().ok())
					== Some(Handle);

				if Matches {
					let _ = State.DebugTrackerFactories.Remove(&Key);
				}
			}

			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Debug:UnregisterTrackerFactory",
			)))
		},

		// Grove dot event subscriptions: record the listener handle through
		// the same Debug::Trait subscription path as the MainThread effects.
		"debug.onDidChangeBreakpoints"
		| "debug.onDidStartDebugSession"
		| "debug.onDidTerminateDebugSession"
		| "debug.onDidChangeActiveDebugSession"
		| "debug.onDidReceiveDebugSessionCustomEvent" => {
			let Handle = PayloadHandle(&Arguments, "handle", 0).unwrap_or(0);

			let Outcome = match command {
				"debug.onDidChangeBreakpoints" => {
					RunTime.Environment.OnDidChangeBreakpoints(Handle).await
				},

				"debug.onDidStartDebugSession" => {
					RunTime.Environment.OnDidStartDebugSession(Handle).await
				},

				"debug.onDidTerminateDebugSession" => {
					RunTime.Environment.OnDidTerminateDebugSession(Handle).await
				},

				"debug.onDidChangeActiveDebugSession" => {
					RunTime
						.Environment
						.OnDidChangeActiveDebugSession(Handle)
						.await
				},

				_ => {
					RunTime
						.Environment
						.OnDidReceiveDebugSessionCustomEvent(Handle)
						.await
				},
			};

			Some(
				Outcome
					.map(|_| json!(null))
					.map_err(|Error| format!("{}: {:?}", command, Error)),
			)
		},

		// Grove's event disposable notification has no separate registry
		// entry; acknowledge it so the extension host is not refused.
		"debug.unregisterEvent" => {
			Some(Store::Discard::Ack(Store::Discard::Reason::New(
				"Debug:UnregisterEvent",
			)))
		},

		_ => None,
	}
}
