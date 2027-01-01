//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast: UpdateWorkSpaceFoldersAndBroadcast

/// Variant that additionally emits a `sky://workspaces/changed` Tauri event
/// so Wind/Sky can update their own caches (recent-folders list, sidebar
/// breadcrumb) without polling `workspaces:getFolders`. Preferred call site
/// whenever the caller already has an `AppHandle` in scope.
///
/// # Reactor mode
///
/// Under `ReactorWorkspaceState` this is an `async fn`: it awaits the folder
/// replacement through the workspace reactor (which returns the delta) before
/// broadcasting. The default mode signature is synchronous.
///
/// # Workspace memento lifecycle
///
/// Captures the workspace identifier before replacing the folders and
/// reconciles the workspace memento path and snapshot after the replacement,
/// before emitting `sky://workspaces/changed`: a changed identity repoints and
/// hydrates the new workspace, an empty window (`NO_WORKSPACE`) clears the path
/// and resets the snapshot, and an unchanged identity preserves the live
/// snapshot. When `ClearConfigurationPath` is true the configuration path is
/// cleared before replacing folders, so folder-only open and close-to-empty
/// flows derive the identifier from the folder URI (or `NO_WORKSPACE`) instead
/// of a stale `.code-workspace` path; `EnterWorkSpace` passes false because it
/// records and hydrates its configuration path itself before broadcasting.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub fn Fn<R: tauri::Runtime>(
	ApplicationHandle: &tauri::AppHandle<R>,

	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,

	Folders: Vec<WorkSpaceFolderStateDTO>,

	ClearConfigurationPath: bool,
) {
	let PreviousIdentifier = super::WorkspaceMemento::CurrentIdentifier(State);

	if ClearConfigurationPath {
		State.Workspace.SetConfigurationPath(None);
	}

	let (Added, Removed) =
		State.Workspace.SetWorkSpaceFoldersReturnDelta(Folders);

	super::WorkspaceMemento::SyncReconcile(State, &PreviousIdentifier);

	BroadcastAndNotify(ApplicationHandle, &State.Workspace, Added, Removed);
}

/// `ReactorWorkspaceState` mode: awaits the folder replacement through the
/// workspace reactor, reconciles the workspace memento, then broadcasts the
/// returned delta.
#[cfg(feature = "ReactorWorkspaceState")]
pub async fn Fn<R: tauri::Runtime>(
	ApplicationHandle: &tauri::AppHandle<R>,

	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,

	Folders: Vec<WorkSpaceFolderStateDTO>,

	ClearConfigurationPath: bool,
) {
	let PreviousIdentifier = super::WorkspaceMemento::CurrentIdentifier(State);

	if ClearConfigurationPath {
		State.Workspace.SetConfigurationPath(None).await;
	}

	let (Added, Removed) =
		State.Workspace.SetWorkSpaceFoldersReturnDelta(Folders).await;

	super::WorkspaceMemento::Reconcile(State, &PreviousIdentifier).await;

	BroadcastAndNotify(ApplicationHandle, &State.Workspace, Added, Removed);
}

/// Emits the broadcast, persists the additions and spawns the delta dispatch
/// for a non-empty delta. An empty delta returns immediately.
fn BroadcastAndNotify<R: tauri::Runtime>(
	ApplicationHandle: &tauri::AppHandle<R>,

	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,

	Added: Vec<WorkSpaceFolderStateDTO>,

	Removed: Vec<WorkSpaceFolderStateDTO>,
) {
	// `tauri::Emitter` was previously imported here because the body
	// called `.emit(...)` directly. Now routed through `LogSkyEmit`
	// (which imports `Emitter` itself), so the local import would be
	// dead code - removed to keep the file warning-clean.
	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let AddedWire: Vec<serde_json::Value> =
		Added.iter().map(FolderToWire).collect();

	let RemovedWire: Vec<serde_json::Value> =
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

	let _ = Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			DispatchDeltaWorkSpaceFolders(Added, Removed, Workspace).await;
		},
	);
}

use Common::IPC::SkyEvent;
use serde_json::{Value, json};
use Vine::Client;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::{
			DispatchDeltaWorkSpaceFolders::Fn as DispatchDeltaWorkSpaceFolders,
			FolderToWire::Fn as FolderToWire,
			PersistRecentlyOpened::Fn as PersistRecentlyOpened,
			WorkspaceWire::Fn as WorkspaceWire,
		},
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
