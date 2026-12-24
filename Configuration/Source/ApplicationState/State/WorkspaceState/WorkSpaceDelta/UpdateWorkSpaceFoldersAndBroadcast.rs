//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast: UpdateWorkSpaceFoldersAndBroadcast

use Common::IPC::SkyEvent;
use serde_json::Value;
use serde_json::json;
use Vine::Client;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO;
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::FolderToWire::Fn as FolderToWire;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::WorkspaceWire::Fn as WorkspaceWire;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::DispatchDeltaWorkSpaceFolders::Fn as DispatchDeltaWorkSpaceFolders;
use crate::ApplicationState::State::WorkspaceState::WorkSpaceDelta::PersistRecentlyOpened::Fn as PersistRecentlyOpened;

/// Variant that additionally emits a `sky://workspaces/changed` Tauri event
/// so Wind/Sky can update their own caches (recent-folders list, sidebar
/// breadcrumb) without polling `workspaces:getFolders`. Preferred call site
/// whenever the caller already has an `AppHandle` in scope.
pub fn Fn<R:tauri::Runtime>(
	ApplicationHandle:&tauri::AppHandle<R>,

	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {
	// `tauri::Emitter` was previously imported here because the body
	// called `.emit(...)` directly. Now routed through `LogSkyEmit`
	// (which imports `Emitter` itself), so the local import would be
	// dead code - removed to keep the file warning-clean.
	let (Added, Removed) = State.SetWorkSpaceFoldersReturnDelta(Folders);

	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let AddedWire:Vec<serde_json::Value> =
		Added.iter().map(FolderToWire).collect();

	let RemovedWire:Vec<serde_json::Value> =
		Removed.iter().map(FolderToWire).collect();

	let Workspace = WorkspaceWire(State);

	let BroadcastPayload = serde_json::json!({
		"added": AddedWire.clone(),
		"folders": State
			.GetWorkSpaceFolders()
			.iter()
			.map(FolderToWire)
			.collect::<Vec<_>>(),
		"removed": RemovedWire.clone(),
	});

	match LogSkyEmit(
		ApplicationHandle,
		SkyEvent::Enum::WorkSpacesChanged.AsStr(),
		BroadcastPayload,
	) {
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"workspaces",
				"warn: [LandFix:WsDelta] sky://workspaces/changed emit \
				 failed: {}",
				Error
			)
		},
	}

	// Persist the additions into the recently-opened list so the next boot's
	// File → Open Recent menu and the Welcome screen can surface them.
	// Mirrors VS Code's `ElectronMainWorkSpacesMainService` behaviour.
	PersistRecentlyOpened(&Added);

	match tokio::runtime::Handle::try_current() {
		Ok(Handle) => {
			Handle.spawn(async move {
				DispatchDeltaWorkSpaceFolders(Added, Removed, Workspace).await;
			});
		},

		Err(_) => {},
	}
}
