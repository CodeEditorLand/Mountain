//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionHost::ExtensionHostRouter::route::Fn: route

/// Routes extension host commands, returning `Some(result)` for handled
/// commands and `None` otherwise.
pub(crate) async fn Fn(
	RunTime: Arc<ApplicationRunTime>,

	ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			// Extension host starter
			Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Create_Extension_Host => {
				dev_log!("exthost", "extensionHostStarter:createExtensionHost");

				Some(ExtensionHostStarterCreate(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Start => {
				dev_log!("exthost", "{}", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Start);

				Some(
					ExtensionHostStarterStart(
						ApplicationHandle.clone(),

						RunTime.clone(),

						Arguments,
					)
					.await,
				)
			},

			Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Kill => {
				dev_log!("exthost", "{}", Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Kill);

				Some(ExtensionHostStarterKill(ApplicationHandle.clone(), RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Get_Exit_Info => {
				dev_log!("exthost", "extensionHostStarter:getExitInfo");

				Some(ExtensionHostStarterGetExitInfo(Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Extension_Host_Starter_Wait_For_Exit => {
				dev_log!("exthost", "extensionHostStarter:waitForExit");

				Some(ExtensionHostStarterWaitForExit(Arguments).await)
			},

			// Extension host message relay
			Store::Foundation::Vocabulary::IPC::Cocoon_Extension_Host_Message => {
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
			Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Reload => {
				let SessionID = super::Session_Argument::Fn(&Arguments);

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

			Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Close => {
				let SessionID = super::Session_Argument::Fn(&Arguments);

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
					#[cfg(not(feature = "ReactorDebug"))]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID);

					#[cfg(feature = "ReactorDebug")]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID)
						.await;
				}

				Some(Outcome)
			},

			Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Attach_Session => {
				let (SessionID, Port, SubID, PID, DebugType) =
					super::Attach_Arguments::Fn(&Arguments);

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
						.and_then(|Each| Each.Body.StdinSender.Sender());

					let ChildPID = PID.or_else(|| {
						Existing.as_ref().and_then(|Each| Each.Body.ChildPID)
					});

					#[cfg(not(feature = "ReactorDebug"))]
					// swallow-policy: justified: RegisterDebugSession returns Ok(()) in both state modes; no failure path
					let _ = RunTime.Environment.ApplicationState.Feature.Debug.RegisterDebugSession(
						crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::New(SessionID.clone(), DebugType, SubID, StdinSender, ChildPID),
					);

					#[cfg(feature = "ReactorDebug")]
					// swallow-policy: justified: RegisterDebugSession returns Ok(()) in both state modes; no failure path
					let _ = RunTime.Environment.ApplicationState.Feature.Debug.RegisterDebugSession(
						crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::New(SessionID.clone(), DebugType, SubID, StdinSender, ChildPID),
					)
					.await;
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("ExtensionHost:ExtensionHostRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Extensionhostdebugservice_Terminate_Session => {
				let SessionID = super::Session_Argument::Fn(&Arguments);

				dev_log!(
					"exthost",

					"extensionhostdebugservice:terminateSession id={}",

					SessionID
				);

				if !SessionID.is_empty() {
					#[cfg(not(feature = "ReactorDebug"))]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID);

					#[cfg(feature = "ReactorDebug")]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Debug
						.UnregisterDebugSession(&SessionID)
						.await;
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("ExtensionHost:ExtensionHostRouter")))
			},

			// Extension-development host atoms: no second extension host or
			// extension-development window exists in Land, so acknowledge.
			"extensionhostdebugservice:attach"
			| "extensionhostdebugservice:terminate"
			| "extensionhostdebugservice:attachToCurrentWindowRenderer"
			| "extensionhostdebugservice:openExtensionDevelopmentHostWindow" => {
				dev_log!("exthost", "{} (acknowledged)", command);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("ExtensionHost:ExtensionHostRouter")))
			},
		},

		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::{
		ExtensionManagement::{
			Cocoon::ExtensionHostMessage::Fn as CocoonExtensionHostMessage,
			ExtensionHost::{
				DebugServiceClose::Dispatch::Fn::Fn as ExtensionHostDebugClose,
				DebugServiceReload::Dispatch::Fn::Fn as ExtensionHostDebugReload,
				StarterCreate::Fn::Fn as ExtensionHostStarterCreate,
				StarterGetExitInfo::Fn as ExtensionHostStarterGetExitInfo,
				StarterKill::Fn as ExtensionHostStarterKill,
				StarterStart::Fn as ExtensionHostStarterStart,
				StarterWaitForExit::Fn::Fn as ExtensionHostStarterWaitForExit,
			},
		},
		Shared::Utilities::Wire::JSONValueHelpers::{
			ArgString::Fn as ArgString,
			ArgStringOr::Fn as ArgStringOr,
			ArgU64::Fn as ArgU64,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
