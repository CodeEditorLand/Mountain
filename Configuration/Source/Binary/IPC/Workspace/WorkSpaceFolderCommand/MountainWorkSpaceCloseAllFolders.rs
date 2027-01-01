//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::MountainWorkSpaceCloseAllFolders: close folders
//!
//! ## Contract
//!
//! - `MountainWorkSpaceCloseAllFolders(AppHandle, State<Arc<ApplicationState>>)
//!   -> Result<Value, String>`: clears the set, broadcasts the removal and
//!   returns `Value::Null`.
//!
//! ## Limits
//!
//! - Never returns `Err`.
//! - `External contract:` the `#[tauri::command]` name is the wire name.

/// Close every workspace folder - equivalent to VS Code's
/// `workbench.action.closeFolder`. Extensions that subscribe to
/// `onDidChangeWorkspaceFolders` receive an event whose `removed` array
/// contains every previously-open folder. Never returns `Err`.
#[tauri::command]
pub async fn MountainWorkSpaceCloseAllFolders(
	app_handle:AppHandle,

	state:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		&app_handle,

		state.inner(),

		Vec::new(),

		true,
	);

	#[cfg(feature = "ReactorWorkspaceState")]
	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		&app_handle,

		state.inner(),

		Vec::new(),

		true,
	)
	.await;

	dev_log!("lifecycle", "[WorkSpaceFolderCommand] All folders closed");

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"BinaryIPC:WorkSpaceFolderCommand",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use tauri::{AppHandle, State};

use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState as ApplicationState,
		WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
	},
	dev_log,
};
