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
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub fn Fn(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	let (Added, Removed) = State.SetWorkSpaceFoldersReturnDelta(Folders);

	Notify(State, Added, Removed);
}

/// `ReactorWorkspaceState` mode: awaits the folder replacement through the
/// workspace reactor, then dispatches the returned delta.
#[cfg(feature = "ReactorWorkspaceState")]
pub async fn Fn(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	let (Added, Removed) = State.SetWorkSpaceFoldersReturnDelta(Folders).await;

	Notify(State, Added, Removed);
}

/// Dispatches a non-empty delta on the current tokio runtime. An empty delta
/// returns immediately.
fn Notify(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct,

	Added:Vec<WorkSpaceFolderStateDTO>,

	Removed:Vec<WorkSpaceFolderStateDTO>,
) {

	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let Workspace = WorkspaceWire(State);

	match tokio::runtime::Handle::try_current() {
		Ok(Handle) => {
			Handle.spawn(async move {
				DispatchDeltaWorkSpaceFolders(Added, Removed, Workspace).await;
			});
		},

		Err(_) => {
			dev_log!(
				"workspaces",

				"warn: [LandFix:WsDelta] No tokio runtime available - delta \
				 dropped ({} added, {} removed)",
				Added.len(),

				Removed.len()
			)
		},
	}
}

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::{
			DispatchDeltaWorkSpaceFolders::Fn as DispatchDeltaWorkSpaceFolders,
			WorkspaceWire::Fn as WorkspaceWire,
		},
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
