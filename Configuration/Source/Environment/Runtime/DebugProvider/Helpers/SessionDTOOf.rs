//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::SessionDTOOf: builds the ext-host `IDebugSessionDTO` for `SessionID`, or `None` when the session is not tracked

/// Builds the ext-host `IDebugSessionDTO` for `SessionID`, or `None` when the
/// session is not tracked.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	SessionID: &str,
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

	let FolderURI = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("folderUri"))
		.cloned()
		.unwrap_or(Value::Null);

	Some(json!({
		"configuration": Meta
		.as_ref()
		.and_then(|Entry| Entry.get("configuration"))
		.cloned()
		.unwrap_or(Value::Null),
		"folderUri": FolderURI,
		"id": SessionID,
		"name": Meta
		.as_ref()
		.and_then(|Entry| Entry.get("name"))
		.and_then(Value::as_str)
		.unwrap_or(Session.Body.DebugType.as_str())
		.to_string(),
		"type": Session.Body.DebugType,
	}))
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
