//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::SessionValue: builds the session DTO returned by `GetDebugSessions` and `GetActiveDebugSession` from the tracked session entry and MainThread metadata

/// Builds the session DTO returned by `GetDebugSessions` and
/// `GetActiveDebugSession` from the tracked session entry and the MainThread
/// name/configuration metadata.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	Session: &DebugSessionEntry,

	Active: Option<&str>,
) -> Value {
	let Meta = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.DebugSessions
		.Get(&Session.Body.SessionID);

	let Name = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("name"))
		.and_then(Value::as_str)
		.unwrap_or(Session.Body.DebugType.as_str())
		.to_string();

	let FolderURI = Meta
		.as_ref()
		.and_then(|Entry| Entry.get("folderUri"))
		.cloned()
		.unwrap_or(Value::Null);

	json!({
		"active": Active == Some(Session.Body.SessionID.as_str()),
		"configuration": Meta
		.as_ref()
		.and_then(|Entry| Entry.get("configuration"))
		.cloned()
		.unwrap_or(Value::Null),
		"folderUri": FolderURI.clone(),
		"hasStdin": Session.Body.StdinSender.Is_Open(),
		"id": Session.Body.SessionID,
		"name": Name,
		"pid": Session.Body.ChildPID,
		"sidecar": Session.Body.SideCarIdentifier,
		"type": Session.Body.DebugType,
		"workspaceFolder": FolderURI.clone(),
	})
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
