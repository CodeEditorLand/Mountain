//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify: UpdateWorkSpaceFoldersAndNotify

/// Convenience wrapper: update the state and fire the delta in one call.
/// Spawns the notification on the current tokio runtime so callers in sync
/// contexts (Tauri command handlers, boot-time seeding) don't have to build an
/// async scope just to reach Cocoon. If no runtime is available (very early
/// boot, unit tests), the notification is dropped - the state still mutates.
pub fn Fn(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::Struct,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {
	let (Added, Removed) = State.SetWorkSpaceFoldersReturnDelta(Folders);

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
