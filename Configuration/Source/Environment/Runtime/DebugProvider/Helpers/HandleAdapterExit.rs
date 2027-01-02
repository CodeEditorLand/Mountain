//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::HandleAdapterExit: handles an adapter exit detected by a reader task, unregistering the session and emitting `sky://debug/sessionEnd`

/// Handles an adapter exit detected by a reader task: unregisters the
/// session, emits `sky://debug/sessionEnd` and notifies the owning sidecar
/// `$acceptDebugSessionTerminated` when the session was still tracked.
pub(crate) async fn Fn(
	State: &Arc<ApplicationState>,

	Handle: &tauri::AppHandle<tauri::Wry>,

	IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait>,

	SessionID: &str,
) {
	#[cfg(not(feature = "ReactorDebug"))]
	let Removed = State.Feature.Debug.UnregisterDebugSession(SessionID);

	#[cfg(feature = "ReactorDebug")]
	let Removed = State.Feature.Debug.UnregisterDebugSession(SessionID).await;

	#[cfg(not(feature = "ReactorDebug"))]
	let _ = State.Feature.Debug.UnregisterDebugAdapterHandle(SessionID);

	#[cfg(feature = "ReactorDebug")]
	let _ = State.Feature.Debug.UnregisterDebugAdapterHandle(SessionID).await;

	let Some(Entry) = Removed else {
		return;
	};

	if let Err(Error) = Handle.emit(
		SkyEvent::Wire::DebugSessionEnd,
		json!({ "sessionId": SessionID }),
	) {
		dev_log!(
			"exthost",
			"warn: [DebugProvider] sky://debug/sessionEnd emit failed for \
			 '{}': {}",
			SessionID,
			Error
		);
	}

	M!(IPCProvider
	.SendNotificationToSideCar(
		Entry.Body.SideCarIdentifier.clone(),

		format!(
			"{}$acceptDebugSessionTerminated",

			Target::Enum::ExtHostDebugService.GetTargetPrefix()
		),

		json!([{
			"id": SessionID,
			"type": Entry.Body.DebugType,
		}]),
	)
	.await |> Best_Effort(|Error| dev_log!(
		"exthost",

		"warn: [DebugProvider] adapter exit notification failed for '{}': {:?}",

		SessionID,

		Error
	)));
}

use std::sync::Arc;

use Common::{
	Debug,
	Debug::ContractDebug as _,
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{DTO::Target, Provider::IPCProviderTrait as _, SkyEvent},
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
