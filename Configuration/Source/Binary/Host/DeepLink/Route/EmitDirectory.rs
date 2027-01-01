//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitDirectory: emit a directory target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Path>) -> Result<(), String>`:
//!   builds a `WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType` for the directory and replaces
//!   the workspace folder set through `UpdateWorkSpaceFoldersAndBroadcast::Fn`.
//!   Under `ReactorWorkspaceState` it is an `async fn` because that broadcast
//!   awaits the workspace reactor write; the default mode signature is
//!   synchronous.
//!
//! ## Limits
//!
//! - Replaces the current folder set; a URL or DTO failure returns
//!   `Err(String)`.

/// Replaces the workspace folder set with one directory through the existing
/// `WorkSpaceDelta` broadcast path.
#[cfg(not(feature = "ReactorWorkspaceState"))]
pub(super) fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Path:&Path,
) -> Result<(), String> {

	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		AppHandle,

		AppState,

		vec![FolderFor(Path)?],

		true,
	);

	Ok(())
}

/// `ReactorWorkspaceState` mode: awaits the folder broadcast through the
/// workspace reactor.
#[cfg(feature = "ReactorWorkspaceState")]
pub(super) async fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Path:&Path,
) -> Result<(), String> {

	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		AppHandle,

		AppState,

		vec![FolderFor(Path)?],

		true,
	)
	.await;

	Ok(())
}

/// Builds the single folder DTO for a directory path.
fn FolderFor(Path:&Path) -> Result<WorkSpaceFolderStateDTO, String> {

	WorkSpaceFolderStateDTO::New(
		Url::from_directory_path(Path).map_err(|()| {
			format!("cannot build a directory URL for {}", Path.display())
		})?,

		Path.file_name()
			.and_then(|Name| Name.to_str())
			.map(str::to_string)
			.unwrap_or_else(|| Path.display().to_string()),

		0,
	)
	.map_err(|Error| format!("workspace folder: {}", Error))
}

use std::path::Path;

use tauri::AppHandle;

use url::Url;

use crate::ApplicationState::{
	DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	State::{
		ApplicationState::StateApplicationState as ApplicationState,
		WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
	},
};
