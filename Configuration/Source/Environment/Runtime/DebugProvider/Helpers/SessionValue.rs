//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::SessionValue: leaf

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
/// Builds the session DTO returned by `GetDebugSessions` and
/// `GetActiveDebugSession` from the tracked session entry and the MainThread
/// name/configuration metadata.
pub(in crate::Environment::Runtime::DebugProvider) fn Fn(
	Environment:&MountainEnvironment,

	Session:&DebugSessionEntry,

	Active:Option<&str>,
) -> Value {
	let Meta = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.DebugSessions
		.Get(&Session.SessionID);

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

	json!({
		"active": Active == Some(Session.SessionID.as_str()),
		"configuration": Configuration,
		"folderUri": FolderUri.clone(),
		"hasStdin": Session.StdinSender.is_some(),
		"id": Session.SessionID,
		"name": Name,
		"pid": Session.ChildPID,
		"sidecar": Session.SideCarIdentifier,
		"type": Session.DebugType,
		"workspaceFolder": FolderUri.clone(),
	})
}
