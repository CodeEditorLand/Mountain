//! # LibraryMountain::Environment::Runtime::DebugProvider::Helpers::HandleAdapterExit: leaf

/// Handles an adapter exit detected by a reader task: unregisters the
/// session, emits `sky://debug/sessionEnd` and notifies the owning sidecar
/// `$acceptDebugSessionTerminated` when the session was still tracked.
pub(crate) async fn Fn(
	State:&Arc<ApplicationState>,

	Handle:&tauri::AppHandle<tauri::Wry>,

	IPCProvider:Arc<dyn IPC::Provider::Trait>,

	SessionID:&str,
) {
	let Removed = State.Feature.Debug.UnregisterDebugSession(SessionID);

	let _ = State.Feature.Debug.UnregisterDebugAdapterHandle(SessionID);

	let Some(Entry) = Removed else {
		return;
	};

	let _ = Handle
		.emit("sky://debug/sessionEnd", json!({ "sessionId": SessionID }));

	if let Err(Error) = IPCProvider
		.SendNotificationToSideCar(
			Entry.SideCarIdentifier.clone(),
			format!(
				"{}$acceptDebugSessionTerminated",
				Target::Enum::ExtHostDebugService.GetTargetPrefix()
			),
			json!([{
				"id": SessionID,
				"type": Entry.DebugType,
			}]),
		)
		.await
	{
		dev_log!(
			"exthost",
			"warn: [DebugProvider] adapter exit notification failed for '{}': {:?}",
			SessionID,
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
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::State::ApplicationState::Struct as ApplicationState,
	ApplicationState::State::FeatureState::Runtime::Debug::BreakpointEntry::Struct as BreakpointEntry,
	ApplicationState::State::FeatureState::Runtime::Debug::DebugSessionEntry::Struct as DebugSessionEntry,
	IPC::WindServiceHandlers::SourceControl::Debug::BreakpointEntries,
	dev_log,
};
