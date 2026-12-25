//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::ObserveDapMessage: leaf

/// Records the active stack item and debug console lines from one DAP
/// message, and forwards non-standard events to Cocoon as
/// `ExtHostDebugService.$acceptDebugSessionCustomEvent`.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	SessionID:&str,

	Message:&Value,
) {
	let Debug = &Environment.ApplicationState.Feature.Debug;

	let MessageType = Message.get("type").and_then(Value::as_str).unwrap_or("");

	// Wake any awaited DAP request (Evaluate/customDebugAdapterRequest) before
	// recording stack/console side effects.
	ResolveDapResponse(&Environment.ApplicationState, Message);

	let EventName = Message.get("event").and_then(Value::as_str);

	let Body = Message.get("body");

	if MessageType == "event" {
		match EventName {
			Some("stopped") => {
				let ThreadID = Body
					.and_then(|Body| Body.get("threadId"))
					.cloned()
					.unwrap_or(Value::Null);

				Debug.SetActiveStackItem(Some(json!({
					"id": ThreadID.clone(),
					"kind": "thread",
					"reason": Body
					.and_then(|Body| Body.get("reason"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
					"sessionId": SessionID,
					"threadId": ThreadID,
				})));
			},

			Some("continued") | Some("terminated") | Some("exited") => {
				let FocusedSession =
					Debug.GetActiveStackItem().and_then(|Item| {
						Item.get("sessionId")
							.and_then(Value::as_str)
							.map(str::to_string)
					});

				if FocusedSession.as_deref() == Some(SessionID) {
					Debug.SetActiveStackItem(None);
				}
			},

			Some("output") => {
				if let Some(Body) = Body {
					let Output = Body
						.get("output")
						.and_then(Value::as_str)
						.unwrap_or("");

					Debug.AppendDebugConsole(
						SessionID,
						Body.get("category")
							.and_then(Value::as_str)
							.unwrap_or("console"),
						Output,
					);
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
			Debug.SetActiveStackItem(Some(json!({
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
			})));
		}
	}

	let Some(EventName) = EventName else {
		return;
	};

	if IsStandardDapEvent(EventName) {
		return;
	}

	let Some(SessionDto) = SessionDtoOf(Environment, SessionID) else {
		return;
	};

	let SideCar = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)
		.map(|Session| Session.SideCarIdentifier)
		.unwrap_or_else(|| "cocoon-main".to_string());

	let Method = format!(
		"{}$acceptDebugSessionCustomEvent",
		Target::Enum::ExtHostDebugService.GetTargetPrefix()
	);

	if let Err(Error) = {
		let Eliminated:Arc<dyn IPC::Provider::Trait> = Environment.Require();

		Eliminated
	}
	.SendNotificationToSideCar(
		SideCar,
		Method,
		json!([
			SessionDto,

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
	Debug::Trait as _,
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::Trait as _},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{
	ApplicationState::State::{
		ApplicationState::Struct as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::Struct as BreakpointEntry,
			DebugSessionEntry::Struct as DebugSessionEntry,
		},
	},
	Environment::MountainEnvironment::MountainEnvironment,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
use super::{
	IsStandardDapEvent::Fn as IsStandardDapEvent,
	ResolveDapResponse::Fn as ResolveDapResponse,
	SessionDtoOf::Fn as SessionDtoOf,
};
