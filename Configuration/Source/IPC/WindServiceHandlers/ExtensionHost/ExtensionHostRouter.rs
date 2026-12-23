//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::ExtensionHostRouter: extension-host command router
//!
//! ## Contract
//!
//! - `route(RunTime, ApplicationHandle, command, Arguments) ->
//!   Option<Result<Value, String>>`: dispatches
//!   `extensionHostStarter:{createExtensionHost,start,kill,getExitInfo,
//!   waitForExit}`, `cocoon:extensionHostMessage` and
//!   `extensionhostdebugservice:{reload,close,attachSession,terminateSession}`.
//! - `attachSession` registers or updates a debug session with the given id;
//!   `terminateSession` unregisters it; both ignore empty session ids.
//! - `attachSession` accepts the positional `[sessionId, port, subId]` shape or
//!   an object `{ sessionId|id, port, subId, pid, debugType|type }`; a supplied
//!   `pid` and `debugType` are recorded on the session entry (default debug
//!   type `extensionHost`), and an existing entry's stdin sender is preserved.
//! - `close` emits/notifies through `DebugServiceClose` with the real session
//!   id and then unregisters the named debug session; `reload` emits/notifies
//!   through `DebugServiceReload` with the real session id, waits for the
//!   reattached Cocoon PID, and keeps the session registered. Both handlers
//!   resolve the target sidecar from the debug session entry (default
//!   `cocoon-main`) and refuse a not-ready extension host explicitly.
//! - `MUST` acknowledge the extension-development debug commands (`attach`,
//!   `terminate`, `attachToCurrentWindowRenderer`,
//!   `openExtensionDevelopmentHostWindow`) with `null`.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `attachSession` cannot attach an mpsc stdin sender from JSON, so
//!   `StdinSender` stays `None` (or the existing sender when the session was
//!   already registered); a session without a PID keeps `None`.
//! - Does not validate the port argument.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		Cocoon::ExtensionHostMessage::Fn as CocoonExtensionHostMessage,
		ExtensionHost::{
			DebugServiceClose::Fn as ExtensionHostDebugClose,
			DebugServiceReload::Fn as ExtensionHostDebugReload,
			StarterCreate::Fn as ExtensionHostStarterCreate,
			StarterGetExitInfo::Fn as ExtensionHostStarterGetExitInfo,
			StarterKill::Fn as ExtensionHostStarterKill,
			StarterStart::Fn as ExtensionHostStarterStart,
			StarterWaitForExit::Fn as ExtensionHostStarterWaitForExit,
		},
		Utilities::JSONValueHelpers::{ArgString, ArgStringOr, ArgU64},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Extracts the attach-session fields from either the positional
/// `[sessionId, port, subId, { pid, debugType }?]` shape or an object
/// `{ sessionId|id, port, subId, pid, debugType|type }`.
fn Attach_Arguments(
	Arguments:&[Value],
) -> (String, u64, String, Option<u32>, String) {
	if let Some(Value::Object(Fields)) = Arguments.first() {
		let SessionID = Fields
			.get("sessionId")
			.or_else(|| Fields.get("id"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let Port = Fields.get("port").and_then(Value::as_u64).unwrap_or(0);

		let SubID = Fields
			.get("subId")
			.or_else(|| Fields.get("sub"))
			.and_then(Value::as_str)
			.unwrap_or("cocoon-main")
			.to_string();

		let PID = Fields
			.get("pid")
			.and_then(Value::as_u64)
			.map(|Each| Each as u32);

		let DebugType = Fields
			.get("debugType")
			.or_else(|| Fields.get("type"))
			.and_then(Value::as_str)
			.filter(|Each| !Each.is_empty())
			.unwrap_or("extensionHost")
			.to_string();

		return (SessionID, Port, SubID, PID, DebugType);
	}

	let SessionID = ArgString(Arguments, 0);

	let Port = ArgU64(Arguments, 1);

	let SubID = ArgStringOr(Arguments, 2, "cocoon-main");

	let Extra = Arguments.get(3);

	let PID = Extra
		.and_then(|Each| match Each {
			Value::Number(Number) => Number.as_u64(),

			Value::Object(Fields) => {
				Fields.get("pid").and_then(Value::as_u64)
			},

			_ => None,
		})
		.map(|Each| Each as u32);

	let DebugType = Extra
		.and_then(|Each| {
			Each.get("debugType").or_else(|| Each.get("type"))
		})
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.unwrap_or("extensionHost")
		.to_string();

	(SessionID, Port, SubID, PID, DebugType)
}

/// The session id of a close/reload/terminate call: `sessionId`/`id` on an
/// object argument, the first string argument, or the second when a window
/// context was prepended.
fn Session_Argument(Arguments:&[Value]) -> String {
	if let Some(Value::Object(Fields)) = Arguments.first() {
		if let Some(Text) = Fields
			.get("sessionId")
			.or_else(|| Fields.get("SessionId"))
			.or_else(|| Fields.get("id"))
			.and_then(Value::as_str)
		{
			return Text.to_string();
		}
	}

	if let Some(Text) = Arguments.first().and_then(Value::as_str) {
		return Text.to_string();
	}

	Arguments
		.get(1)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
}

/// Routes extension host commands, returning `Some(result)` for handled
/// commands and `None` otherwise.
pub(crate) async fn route(
	RunTime:Arc<ApplicationRunTime>,

	ApplicationHandle:tauri::AppHandle,

	command:&str,

	Arguments:Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			// Extension host starter
			Store::Vocabulary::IPC::Extension_Host_Starter_Create_Extension_Host => {
				dev_log!("exthost", "extensionHostStarter:createExtensionHost");

				Some(ExtensionHostStarterCreate(Arguments).await)
			},

			Store::Vocabulary::IPC::Extension_Host_Starter_Start => {
				dev_log!("exthost", "{}", Store::Vocabulary::IPC::Extension_Host_Starter_Start);

				Some(ExtensionHostStarterStart(Arguments).await)
			},

			Store::Vocabulary::IPC::Extension_Host_Starter_Kill => {
				dev_log!("exthost", "{}", Store::Vocabulary::IPC::Extension_Host_Starter_Kill);

				Some(ExtensionHostStarterKill(ApplicationHandle.clone(), RunTime.clone(), Arguments).await)
			},

			Store::Vocabulary::IPC::Extension_Host_Starter_Get_Exit_Info => {
				dev_log!("exthost", "extensionHostStarter:getExitInfo");

				Some(ExtensionHostStarterGetExitInfo(Arguments).await)
			},

			Store::Vocabulary::IPC::Extension_Host_Starter_Wait_For_Exit => {
				dev_log!("exthost", "extensionHostStarter:waitForExit");

				Some(ExtensionHostStarterWaitForExit(Arguments).await)
			},

			// Extension host message relay
			Store::Vocabulary::IPC::Cocoon_Extension_Host_Message => {
				dev_log!("exthost", "cocoon:extensionHostMessage");

				Some(
					CocoonExtensionHostMessage(
						ApplicationHandle.clone(),

						Arguments,
					)
					.await,
				)
			},

			// Extension host debug service
			Store::Vocabulary::IPC::Extensionhostdebugservice_Reload => {
				let SessionID = Session_Argument(&Arguments);

				dev_log!(
					"exthost",
					"extensionhostdebugservice:reload id={}",
					SessionID
				);

				Some(
					ExtensionHostDebugReload(
						ApplicationHandle.clone(),

						RunTime.clone(),

						SessionID,
					)
					.await,
				)
			},

			Store::Vocabulary::IPC::Extensionhostdebugservice_Close => {
				let SessionID = Session_Argument(&Arguments);

				dev_log!(
					"exthost",
					"extensionhostdebugservice:close id={}",
					SessionID
				);

				let Outcome = ExtensionHostDebugClose(
					ApplicationHandle.clone(),

					RunTime.clone(),

					SessionID.clone(),
				)
				.await;

				if !SessionID.is_empty() {
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID);
				}

				Some(Outcome)
			},

			Store::Vocabulary::IPC::Extensionhostdebugservice_Attach_Session => {
				let (SessionID, Port, SubID, PID, DebugType) =
					Attach_Arguments(&Arguments);

				dev_log!(
					"exthost",

					"extensionhostdebugservice:attachSession id={} port={} \
					 sub={} pid={:?} debugType={}",

					SessionID,

					Port,

					SubID,

					PID,

					DebugType
				);

				if !SessionID.is_empty() {
					let Existing = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.GetDebugSession(&SessionID);

					let StdinSender = Existing
						.as_ref()
						.and_then(|Each| Each.StdinSender.clone());

					let ChildPID = PID.or_else(|| {
						Existing.as_ref().and_then(|Each| Each.ChildPID)
					});

					let _ = RunTime.Environment.ApplicationState.Feature.Debug.RegisterDebugSession(
						crate::ApplicationState::State::FeatureState::Debug::DebugSessionEntry {
							SessionID:SessionID.clone(),
							DebugType,
							SideCarIdentifier:SubID,
							StdinSender,
							ChildPID,
						},
					);
				}

				Some(Store::Discard::Ack(Store::Discard::Reason::New("ExtensionHost:ExtensionHostRouter")))
			},

			Store::Vocabulary::IPC::Extensionhostdebugservice_Terminate_Session => {
				let SessionID = Session_Argument(&Arguments);

				dev_log!(
					"exthost",

					"extensionhostdebugservice:terminateSession id={}",

					SessionID
				);

				if !SessionID.is_empty() {
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID);
				}

				Some(Store::Discard::Ack(Store::Discard::Reason::New("ExtensionHost:ExtensionHostRouter")))
			},

			// Extension-development host atoms: no second extension host or
			// extension-development window exists in Land, so acknowledge.
			"extensionhostdebugservice:attach"
			| "extensionhostdebugservice:terminate"
			| "extensionhostdebugservice:attachToCurrentWindowRenderer"
			| "extensionhostdebugservice:openExtensionDevelopmentHostWindow" => {
				dev_log!("exthost", "{} (acknowledged)", command);

				Some(Store::Discard::Ack(Store::Discard::Reason::New("ExtensionHost:ExtensionHostRouter")))
			},
		},

		Fallback: None,
	}
}
