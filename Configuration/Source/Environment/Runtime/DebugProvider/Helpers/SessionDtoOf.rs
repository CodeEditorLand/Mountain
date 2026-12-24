//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::SessionDtoOf: leaf

/// Builds the ext-host `IDebugSessionDto` for `SessionID`, or `None` when the
/// session is not tracked.
pub(crate) fn Fn(
	Environment:&MountainEnvironment,

	SessionID:&str,
) -> Option<Value> {
	let Session = Environment
		.ApplicationState
		.Feature
		.Debug
		.GetDebugSession(SessionID)?;

	let Meta = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.DebugSessions
		.Get(SessionID);

	let Name = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("name"))
		.and_then(Value::as_str)
		.unwrap_or(Session.DebugType.as_str())
		.to_string();

	let Configuration = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("configuration"))
		.cloned()
		.unwrap_or(Value::Null);

	let FolderUri = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("folderUri"))
		.cloned()
		.unwrap_or(Value::Null);

	Some(json!({
		"configuration": Configuration,
		"folderUri": FolderUri,
		"id": SessionID,
		"name": Name,
		"type": Session.DebugType,
	}))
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
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct as BreakpointEntry,
	ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct as DebugSessionEntry,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
