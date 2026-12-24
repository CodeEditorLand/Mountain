//! # LibraryMountain::Environment::Runtime::DebugProvider::Methods::RecordStartedSession: leaf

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
use super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct as BreakpointEntry,
	ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct as DebugSessionEntry,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};

use super::super::Helpers::NowMillis::Fn as NowMillis;
impl MountainEnvironment {
/// Records the session metadata in MainThread state and focuses the new
	/// session.
	pub(in crate::Environment::Runtime::DebugProvider) fn RecordStartedSession(
		&self,

		SessionID:&str,

		FolderURI:Option<&Url>,

		Configuration:&Value,
	) {
		let TrackedType = self
			.ApplicationState
			.Feature
			.Debug
			.GetDebugSession(SessionID)
			.map(|Session| Session.DebugType);

		let ConfiguredType =
			Configuration.get("type").and_then(Value::as_str).unwrap_or("");

		let DebugType = TrackedType.as_deref().unwrap_or(ConfiguredType);

		let ConfiguredName = Configuration
			.get("name")
			.and_then(Value::as_str)
			.unwrap_or(DebugType)
			.to_string();

		let Existing = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.DebugSessions
			.Get(SessionID);

		let ExistingName = Existing.as_ref().and_then(|Entry| {
			Entry.get("name").and_then(Value::as_str).map(str::to_string)
		});

		let Name = ExistingName.unwrap_or(ConfiguredName);

		let SessionType = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("type").and_then(Value::as_str))
			.unwrap_or(DebugType)
			.to_string();

		let ConfigurationValue = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("configuration").cloned())
			.unwrap_or_else(|| Configuration.clone());

		let FolderUriValue = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("folderUri").cloned())
			.unwrap_or_else(|| {
				FolderURI
					.map(|Url| Value::String(Url.as_str().to_string()))
					.unwrap_or(Value::Null)
			});

		self.ApplicationState
			.Feature
			.Debug
			.SetActiveDebugSession(Some(SessionID.to_string()));

		self.ApplicationState.Feature.MainThread.Services.DebugSessions.Merge(
			SessionID.to_string(),
			json!({
				"configuration": ConfigurationValue,
				"folderUri": FolderUriValue,
				"name": Name,
				"sessionId": SessionID,
				"startedAt": NowMillis(),
				"type": SessionType,
			}),
		);
	}
}
