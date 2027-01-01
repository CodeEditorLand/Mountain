//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify: UpdateWorkSpaceFoldersAndNotify

/// Convenience wrapper: update the state and fire the delta in one call.
/// Spawns the notification on the current tokio runtime so callers in sync
/// contexts (Tauri command handlers, boot-time seeding) don't have to build an
/// async scope just to reach Cocoon. If no runtime is available (very early
/// boot, unit tests), the notification is dropped - the state still mutates.
///
/// # Reactor mode
///
/// Under `ReactorWorkspaceState` this is an `async fn`: it awaits the folder
/// replacement through the workspace reactor (which returns the delta) before
/// dispatching the delta. The default mode signature is synchronous.
///
/// # Workspace memento lifecycle
///
/// Captures the workspace identifier before replacing the folders and
/// reconciles the workspace memento path and snapshot after the replacement,
/// before dispatching the delta: a changed identity repoints and hydrates the
/// new workspace, an empty window (`NO_WORKSPACE`) clears the path and resets
/// the snapshot, and an unchanged identity preserves the live snapshot.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub fn Fn(
	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	let PreviousIdentifier = super::WorkspaceMemento::CurrentIdentifier(State);

	let (Added, Removed) =
		State.Workspace.SetWorkSpaceFoldersReturnDelta(Folders);

	super::WorkspaceMemento::SyncReconcile(State, &PreviousIdentifier);

	Notify(&State.Workspace, Added, Removed);
}

/// `ReactorWorkspaceState` mode: awaits the folder replacement through the
/// workspace reactor, reconciles the workspace memento, then dispatches the
/// returned delta.
#[cfg(feature = "ReactorWorkspaceState")]
pub async fn Fn(
	State:&crate::ApplicationState::State::ApplicationState::StateApplicationState,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	let PreviousIdentifier = super::WorkspaceMemento::CurrentIdentifier(State);

	let (Added, Removed) =
		State.Workspace.SetWorkSpaceFoldersReturnDelta(Folders).await;

	super::WorkspaceMemento::Reconcile(State, &PreviousIdentifier).await;

	Notify(&State.Workspace, Added, Removed);
}

/// Dispatches a non-empty delta on the current tokio runtime. An empty delta
/// returns immediately.
fn Notify(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::WorkspaceStateWorkspaceStateRow,

	Added:Vec<WorkSpaceFolderStateDTO>,

	Removed:Vec<WorkSpaceFolderStateDTO>,
) {

	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let Workspace = WorkspaceWire(State);

	if Hosted::Execution::Runtime::Available() {
		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
				DispatchDeltaWorkSpaceFolders(Added, Removed, Workspace).await;
			},
		);
	} else {
		dev_log!(
			"workspaces",

			"warn: [LandFix:WsDelta] No tokio runtime available - delta \
			 dropped ({} added, {} removed)",
			Added.len(),

			Removed.len()
		)
	}
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::{
			DispatchDeltaWorkSpaceFolders::Fn as DispatchDeltaWorkSpaceFolders,
			WorkspaceWire::Fn as WorkspaceWire,
		},
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
