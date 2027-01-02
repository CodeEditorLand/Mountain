//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::ObserveDAPMessage: records the active stack item and debug console lines from one DAP message and forwards non-standard events to Cocoon

/// Records the active stack item and debug console lines from one DAP
/// message, and forwards non-standard events to Cocoon as
/// `ExtHostDebugService.$acceptDebugSessionCustomEvent`.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	SessionID: &str,

	Message: &Value,
) {
	let Debug = &Environment.ApplicationState.Feature.Debug;

	let MessageType = Message.get("type").and_then(Value::as_str).unwrap_or("");

	// Wake any awaited DAP request (Evaluate/customDebugAdapterRequest) before
	// recording stack/console side effects.
	#[cfg(not(feature = "ReactorDebug"))]
	ResolveDAPResponse(&Environment.ApplicationState, Message);

	#[cfg(feature = "ReactorDebug")]
	ResolveDAPResponse(&Environment.ApplicationState, Message).await;

	let EventName = Message.get("event").and_then(Value::as_str);

	let Body = Message.get("body");

	if MessageType == "event" {
		match EventName {
			Some("stopped") => {
				let ThreadID = Body
					.and_then(|Body| Body.get("threadId"))
					.cloned()
					.unwrap_or(Value::Null);

				let StackItem = Some(json!({
					"id": ThreadID.clone(),
					"kind": "thread",
					"reason": Body
					.and_then(|Body| Body.get("reason"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
					"sessionId": SessionID,
					"threadId": ThreadID,
				}));

				#[cfg(not(feature = "ReactorDebug"))]
				Debug.SetActiveStackItem(StackItem);

				#[cfg(feature = "ReactorDebug")]
				Debug.SetActiveStackItem(StackItem).await;
			},

			Some("continued") | Some("terminated") | Some("exited") => {
				let FocusedSession =
					Debug.GetActiveStackItem().and_then(|Item| {
						Item.get("sessionId")
							.and_then(Value::as_str)
							.map(str::to_string)
					});

				if FocusedSession.as_deref() == Some(SessionID) {
					#[cfg(not(feature = "ReactorDebug"))]
					Debug.SetActiveStackItem(None);

					#[cfg(feature = "ReactorDebug")]
					Debug.SetActiveStackItem(None).await;
				}
			},

			Some("output") => {
				if let Some(Body) = Body {
					let Output = Body
						.get("output")
						.and_then(Value::as_str)
						.unwrap_or("");

					let Category = Body
						.get("category")
						.and_then(Value::as_str)
						.unwrap_or("console");

					#[cfg(not(feature = "ReactorDebug"))]
					Debug.AppendDebugConsole(SessionID, Category, Output);

					#[cfg(feature = "ReactorDebug")]
					Debug.AppendDebugConsole(SessionID, Category, Output).await;
				}
			},

			_ => {},
		}
	} else if MessageType == "response"
		&& Message.get("command").and_then(Value::as_str) == Some("stackTrace")
	{
		if let Some(Frame) = Body
			.and_then(|Body| Body.get("stackFrames"))
			.and_then(Value::as_array)
			.and_then(|Frames| Frames.first())
		{
			let StackItem = Some(json!({
				"column": Frame
					.get("column")
					.cloned()
					.unwrap_or(Value::Null),
				"frameId": Frame.get("id").cloned().unwrap_or(Value::Null),
				"id": Frame.get("id").cloned().unwrap_or(Value::Null),
				"kind": "stackFrame",
				"line": Frame.get("line").cloned().unwrap_or(Value::Null),
				"name": Frame.get("name").cloned().unwrap_or(Value::Null),
				"sessionId": SessionID,
				"sourceUri": Frame
					.get("source")
					.and_then(|Source| Source.get("path"))
					.cloned()
					.unwrap_or(Value::Null),
				"threadId": Frame
					.get("threadId")
					.cloned()
					.unwrap_or(Value::Null),
			}));

			#[cfg(not(feature = "ReactorDebug"))]
			Debug.SetActiveStackItem(StackItem);

			#[cfg(feature = "ReactorDebug")]
			Debug.SetActiveStackItem(StackItem).await;
		}
	}

	let Some(EventName) = EventName else {
		return;
	};

	if IsStandardDAPEvent(EventName) {
		return;
	}

	let Some(SessionDTO) = SessionDTOOf(Environment, SessionID) else {
		return;
	};

	let SideCar = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)
		.map(|Session| Session.Body.SideCarIdentifier)
		.unwrap_or_else(|| "cocoon-main".to_string());

	let Method = format!(
		"{}$acceptDebugSessionCustomEvent",
		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	);

	if let Err(Error) = {
		let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
			Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		SideCar,
		Method,
		json!([
			SessionDTO,

			{
				"body": Message.get("body").cloned().unwrap_or(Value::Null),
				"event": EventName,
			}
		]),
	)
	.await
	{
		dev_log!(
			"debug",
			"warn: [DebugProvider] custom event fan-out failed: {:?}",
			Error
		);
	}
}

use std::sync::Arc;

use Common::{
	Debug,
	Debug::ContractDebug as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
			DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
use super::{
	IsStandardDAPEvent::Fn as IsStandardDAPEvent,
	ResolveDAPResponse::Fn as ResolveDAPResponse,
	SessionDTOOf::Fn as SessionDTOOf,
};
