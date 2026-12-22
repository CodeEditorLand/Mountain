//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionHost::ExtensionHostRouter: extension-host command router
//!
//! ## Contract
//!
//! - `route(RunTime, ApplicationHandle, command, Arguments) ->
//!   Option<Result<Value, String>>`: dispatches
//!   `extensionHostStarter:{createExtensionHost,start,kill,getExitInfo,
//!   waitForExit}`, `cocoon:extensionHostMessage` and
//!   `extensionhostdebugservice:{reload,close,attachSession,terminateSession}`.
//! - `attachSession` registers a debug session with the given id when absent;
//!   `terminateSession` unregisters it; both ignore empty session ids.
//! - `MUST` acknowledge the extension-development debug commands (`attach`,
//!   `terminate`, `attachToCurrentWindowRenderer`,
//!   `openExtensionDevelopmentHostWindow`) with `null`.
//! - Refuses any other command with `None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `attachSession` records debug type `"unknown"` and no PID or stdin.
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
				dev_log!("exthost", "extensionhostdebugservice:reload");

				Some(ExtensionHostDebugReload(ApplicationHandle.clone()).await)
			},

			Store::Vocabulary::IPC::Extensionhostdebugservice_Close => {
				dev_log!("exthost", "extensionhostdebugservice:close");

				Some(ExtensionHostDebugClose(ApplicationHandle.clone()).await)
			},

			Store::Vocabulary::IPC::Extensionhostdebugservice_Attach_Session => {
				let SessionID = ArgString(&Arguments, 0);

				let Port = ArgU64(&Arguments, 1);

				let SubID = ArgStringOr(&Arguments, 2, "cocoon-main");

				dev_log!(
					"exthost",

					"extensionhostdebugservice:attachSession id={} port={} sub={}",

					SessionID,

					Port,

					SubID
				);

				if !SessionID.is_empty() {
					let AlreadyRegistered = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.GetDebugSession(&SessionID)
						.is_some();

					if !AlreadyRegistered {
						let _ = RunTime.Environment.ApplicationState.Feature.Debug.RegisterDebugSession(
							crate::ApplicationState::State::FeatureState::Debug::DebugSessionEntry {
								SessionID:SessionID.clone(),
								DebugType:"unknown".to_string(),
								SideCarIdentifier:SubID,
								StdinSender:None,
								ChildPID:None,
							},
						);
					}
				}

				Some(Store::Discard::Ack(Store::Discard::Reason::New("ExtensionHost:ExtensionHostRouter")))
			},

			Store::Vocabulary::IPC::Extensionhostdebugservice_Terminate_Session => {
				let SessionID = ArgString(&Arguments, 0);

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
