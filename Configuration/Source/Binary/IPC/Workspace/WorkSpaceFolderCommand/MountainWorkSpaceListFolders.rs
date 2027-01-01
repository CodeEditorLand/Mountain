//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::MountainWorkSpaceListFolders: list folders
//!
//! ## Contract
//!
//! - `MountainWorkSpaceListFolders(State<Arc<ApplicationState>>) ->
//!   Result<Vec<WorkSpaceFolderPayload::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType>, String>`: returns the current
//!   folder set without mutating state.
//!
//! ## Limits
//!
//! - Never returns `Err`; the `Result` matches the Tauri command convention.

/// Return the current workspace folder set without mutating anything.
///
/// Never returns `Err`; the `Result` matches the Tauri command convention.
#[tauri::command]
pub async fn MountainWorkSpaceListFolders(
	state:State<'_, Arc<ApplicationState>>,
) -> Result<Vec<WorkSpaceFolderPayload::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType>, String> {

	Ok(state
		.Workspace
		.GetWorkSpaceFolders()
		.iter()
		.map(WorkSpaceFolderPayload::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType::from)
		.collect())
}

use std::sync::Arc;

use tauri::State;

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;

use super::WorkSpaceFolderPayload;
