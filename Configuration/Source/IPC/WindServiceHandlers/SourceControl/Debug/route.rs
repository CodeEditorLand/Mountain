//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Debug::route::Fn: routes debug commands, returning `Some(result)` for handled commands and `None` otherwise

/// Routes debug commands, returning `Some(result)` for handled commands and
/// `None` otherwise.
pub(crate) async fn Fn(
	_ApplicationHandle: tauri::AppHandle,

	RunTime: Arc<ApplicationRunTime>,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	match command {
		// Grove dot wire `debug.startDebugging`: run the shared Debug.Start
		// effect (session registration and optional DAP adapter spawn) and
		// return its outcome. Under native extension-host RPC the provider
		// boundary refuses Mountain-native debug sessions with a structured
		// NotImplemented result (stock MainThreadDebugService owns debug
		// there); the legacy colon IPC wire below only relays to Cocoon.
		"debug.startDebugging" => {
			let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

			let Folder = Payload
				.get("folderUri")
				.or_else(|| Payload.get("folder"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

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

			let Outcome = match crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::Fn::<tauri::Wry>(
				"Debug.Start",

				json!([Folder, Config]),
			) {
				Some(Ok(task)) => task(RunTime.clone()).await,

				Some(Err(Error)) => Err(Error),

				None => Err(
					"debug.startDebugging: Debug.Start effect unavailable"
						.to_string(),
				),
			};

			Some(Outcome.map(|_| json!(true)))
		},

		// `debug:startDebugging`: legacy colon IPC wire, the ext-host relay.
		// Stock `MainThreadDebugService` / Cocoon owns ext-host debug sessions,
		// so the colon wire only forwards; the native `Debug.Start` effect
		// belongs to the Grove dot wire above.
		Store::Foundation::Vocabulary::IPC::Debug::Start_Debugging::Const => {
			Some(super::ForwardToCocoon::Fn("debug", command, Arguments).await)
		},

		// Grove dot wire `debug.stopDebugging`: run the shared Debug.Stop
		// effect (DAP disconnect, session teardown, Cocoon termination notice);
		// refused with a structured NotImplemented result under native
		// extension-host RPC like `debug.startDebugging`.
		"debug.stopDebugging" => {
			let Primary = super::PayloadText::Fn(&Arguments, "sessionId", 0);

			let SessionID = if Primary.is_empty() {
				let Alt = super::PayloadText::Fn(&Arguments, "id", 0);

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
			};

			let Outcome = match crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::Fn::<tauri::Wry>(
				"Debug.Stop",

				json!([SessionID]),
			) {
				Some(Ok(task)) => task(RunTime.clone()).await,

				Some(Err(Error)) => Err(Error),

				None => Err(
					"debug.stopDebugging: Debug.Stop effect unavailable"
						.to_string(),
				),
			};

			Some(Outcome.map(|_| json!(null)))
		},

		// `debug:stopDebugging`: legacy colon IPC wire, the ext-host relay; the
		// native `Debug.Stop` effect belongs to the Grove dot wire above.
		Store::Foundation::Vocabulary::IPC::Debug::Stop_Debugging::Const => {
			Some(super::ForwardToCocoon::Fn("debug", command, Arguments).await)
		},

		// `debug:addBreakpoints`: delegate to the debug provider so the one
		// store, normalized delta and Cocoon `$onDidChangeBreakpoints` fan-out
		// are shared with the Track/Common path.
		Store::Foundation::Vocabulary::IPC::Debug::Add_Breakpoints::Const => {
			let Breakpoints = Arguments
				.first()
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			if Breakpoints.is_empty() {
				return Some(Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Debug:AddBreakpoints:Empty",
					),
				));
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
		Store::Foundation::Vocabulary::IPC::Debug::Get_Breakpoints::Const
		| "debug:breakpoints" => {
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
		Store::Foundation::Vocabulary::IPC::Debug::Remove_Breakpoints::Const => {
			let Breakpoints = Arguments
				.first()
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default();

			if Breakpoints.is_empty() {
				return Some(Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Debug:RemoveBreakpoints:Empty",
					),
				));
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

			Some(Ok(super::SourceURI::Fn(&Source, &SessionID)))
		},

		// `debug:getSessions`: stock `MainThreadDebugService` / Cocoon owns
		// extension-host debug sessions, so relay first. Only when Cocoon
		// returns no session list (disconnected or null) fall back to the
		// Mountain provider's native sessions.
		Store::Foundation::Vocabulary::IPC::Debug::Get_Sessions::Const => {
			match super::ForwardToCocoon::Fn("debug", command, Arguments).await
			{
				Ok(Value::Null) => {
					Some(
						RunTime
							.Environment
							.GetDebugSessions()
							.await
							.map(|Sessions| json!(Sessions))
							.map_err(|Error| {
								format!("{}: {:?}", command, Error)
							}),
					)
				},

				Other => Some(Other),
			}
		},

		// Grove dot registration lifecycle: share the same Debug::ContractDebug
		// registration paths as the MainThread effects.
		"debug.registerDebugConfigurationProvider" => {
			let DebugType = super::PayloadText::Fn(&Arguments, "type", 0);

			let Some(Handle) =
				super::PayloadHandle::Fn(&Arguments, "handle", 1)

			else {
				return Some(Err(
					"debug.registerDebugConfigurationProvider: missing handle"
						.to_string(),
				));
			};

			let Sidecar = {
				let Value = super::PayloadText::Fn(&Arguments, "sidecar", 3);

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
			let Some(Handle) =
				super::PayloadHandle::Fn(&Arguments, "handle", 0)

			else {
				return Some(Err(
					"debug.unregisterDebugConfigurationProvider: missing \
					 handle"
						.to_string(),
				));
			};

			#[cfg(not(feature = "ReactorDebug"))]
			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.UnregisterDebugConfigurationProviderByHandle(Handle);

			#[cfg(feature = "ReactorDebug")]
			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.UnregisterDebugConfigurationProviderByHandle(Handle)
				.await;

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Debug:UnregisterConfigurationProvider",
				),
			))
		},

		"debug.registerDebugAdapterDescriptorFactory" => {
			let DebugType = super::PayloadText::Fn(&Arguments, "type", 0);

			let Some(Handle) =
				super::PayloadHandle::Fn(&Arguments, "handle", 1)

			else {
				return Some(Err(
					"debug.registerDebugAdapterDescriptorFactory: missing \
					 handle"
						.to_string(),
				));
			};

			let Sidecar = {
				let Value = super::PayloadText::Fn(&Arguments, "sidecar", 3);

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
			let Some(Handle) =
				super::PayloadHandle::Fn(&Arguments, "handle", 0)

			else {
				return Some(Err(
					"debug.unregisterDebugAdapterDescriptorFactory: missing \
					 handle"
						.to_string(),
				));
			};

			#[cfg(not(feature = "ReactorDebug"))]
			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.UnregisterDebugAdapterDescriptorFactoryByHandle(Handle);

			#[cfg(feature = "ReactorDebug")]
			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.Debug
				.UnregisterDebugAdapterDescriptorFactoryByHandle(Handle)
				.await;

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Debug:UnregisterDescriptorFactory",
				),
			))
		},

		"debug.registerDebugAdapterTrackerFactory" => {
			let DebugType = super::PayloadText::Fn(&Arguments, "type", 0);

			let Some(Handle) =
				super::PayloadHandle::Fn(&Arguments, "handle", 1)

			else {
				return Some(Err(
					"debug.registerDebugAdapterTrackerFactory: missing \
					 handle"
						.to_string(),
				));
			};

			let Sidecar = {
				let Value = super::PayloadText::Fn(&Arguments, "sidecar", 3);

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
			let Some(Handle) =
				super::PayloadHandle::Fn(&Arguments, "handle", 0)

			else {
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
				if Key
					.rsplit_once(':')
					.and_then(|(_, Tail)| Tail.parse::<u32>().ok())

					== Some(Handle)

				{
					// swallow-policy: justified: MainThreadWrite Remove returns
					// the removed factory; not a failure
					let _ = crate::MainThreadWrite!(
						State.DebugTrackerFactories,

						Remove(&Key)
					);
				}
			}

			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Debug:UnregisterTrackerFactory",
				),
			))
		},

		// Grove dot event subscriptions: record the listener handle through
		// the same Debug::ContractDebug subscription path as the MainThread
		// effects.
		"debug.onDidChangeBreakpoints"
		| "debug.onDidStartDebugSession"
		| "debug.onDidTerminateDebugSession"
		| "debug.onDidChangeActiveDebugSession"
		| "debug.onDidReceiveDebugSessionCustomEvent" => {
			let Handle =
				super::PayloadHandle::Fn(&Arguments, "handle", 0).unwrap_or(0);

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
			Some(Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::DiscardReasonRow::New(
					"Debug:UnregisterEvent",
				),
			))
		},

		_ => None,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};
use Common::Debug::ContractDebug as _;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
