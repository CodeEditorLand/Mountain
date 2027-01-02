//! # LibraryMountain::Environment::Runtime::DebugProvider::Methods::RecordStartedSession: records the session metadata in MainThread state and focuses the new session

#[cfg(not(feature = "ReactorDebug"))]
impl MountainEnvironment {
	/// Records the session metadata in MainThread state and focuses the new
	/// session.
	pub(crate) fn RecordStartedSession(
		&self,

		SessionID: &str,

		FolderURI: Option<&Url>,

		Configuration: &Value,
	) {
		let TrackedType = self
			.ApplicationState
			.Feature
			.Debug
			.GetDebugSession(SessionID)
			.map(|Session| Session.Body.DebugType);

		let DebugType = TrackedType.as_deref().unwrap_or(
			Configuration.get("type").and_then(Value::as_str).unwrap_or(""),
		);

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

		let Name = ExistingName.unwrap_or(
			Configuration
				.get("name")
				.and_then(Value::as_str)
				.unwrap_or(DebugType)
				.to_string(),
		);

		let SessionType = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("type").and_then(Value::as_str))
			.unwrap_or(DebugType)
			.to_string();

		self.ApplicationState
			.Feature
			.Debug
			.SetActiveDebugSession(Some(SessionID.to_string()));

		crate::MainThreadWriteSync!(
			self.ApplicationState.Feature.MainThread.Services.DebugSessions,
			Merge(
				SessionID.to_string(),
				json!({
					"configuration": Existing
				.as_ref()
				.and_then(|Entry| Entry.get("configuration").cloned())
				.unwrap_or_else(|| Configuration.clone()),
					"folderUri": Existing
				.as_ref()
				.and_then(|Entry| Entry.get("folderUri").cloned())
				.unwrap_or_else(|| {
					FolderURI
						.map(|Url| Value::String(Url.as_str().to_string()))
						.unwrap_or(Value::Null)
				}),
					"name": Name,
					"sessionId": SessionID,
					"startedAt": NowMillis(),
					"type": SessionType,
				}),
			)
		);
	}
}

/// `ReactorDebug` mode: records the session metadata in MainThread state and
/// focuses the new session through the session reactor.
#[cfg(feature = "ReactorDebug")]
impl MountainEnvironment {
	/// Records the session metadata in MainThread state and focuses the new
	/// session.
	pub(crate) async fn RecordStartedSession(
		&self,

		SessionID: &str,

		FolderURI: Option<&Url>,

		Configuration: &Value,
	) {
		let TrackedType = self
			.ApplicationState
			.Feature
			.Debug
			.GetDebugSession(SessionID)
			.map(|Session| Session.Body.DebugType);

		let DebugType = TrackedType.as_deref().unwrap_or(
			Configuration.get("type").and_then(Value::as_str).unwrap_or(""),
		);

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

		let Name = ExistingName.unwrap_or(
			Configuration
				.get("name")
				.and_then(Value::as_str)
				.unwrap_or(DebugType)
				.to_string(),
		);

		let SessionType = Existing
			.as_ref()
			.and_then(|Entry| Entry.get("type").and_then(Value::as_str))
			.unwrap_or(DebugType)
			.to_string();

		self.ApplicationState
			.Feature
			.Debug
			.SetActiveDebugSession(Some(SessionID.to_string()))
			.await;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.DebugSessions,
			Merge(
				SessionID.to_string(),
				json!({
					"configuration": Existing
				.as_ref()
				.and_then(|Entry| Entry.get("configuration").cloned())
				.unwrap_or_else(|| Configuration.clone()),
					"folderUri": Existing
				.as_ref()
				.and_then(|Entry| Entry.get("folderUri").cloned())
				.unwrap_or_else(|| {
					FolderURI
						.map(|Url| Value::String(Url.as_str().to_string()))
						.unwrap_or(Value::Null)
				}),
					"name": Name,
					"sessionId": SessionID,
					"startedAt": NowMillis(),
					"type": SessionType,
				}),
			)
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

use super::super::{
	super::super::MountainEnvironment::MountainEnvironment,
	Helpers::NowMillis::Fn as NowMillis,
};
use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState as ApplicationState,
		FeatureState::Runtime::Debug::{
			BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
			DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
		},
	},
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
