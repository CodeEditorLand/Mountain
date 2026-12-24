//! # LibraryMountain::Binary::Host::DeepLink::Route::EmitDirectory: emit a directory target
//!
//! ## Contract
//!
//! - `Fn(<AppHandle>, <ApplicationState>, <Path>) -> Result<(), String>`:
//!   builds a `WorkSpaceFolderStateDTO::Struct` for the directory and replaces
//!   the workspace folder set through
//!   `UpdateWorkSpaceFoldersAndBroadcast::Fn`.
//!
//! ## Limits
//!
//! - Replaces the current folder set; a URL or DTO failure returns
//!   `Err(String)`.

/// Replaces the workspace folder set with one directory through the existing
/// `WorkSpaceDelta` broadcast path.
pub(super) fn Fn(
	AppHandle:&AppHandle,

	AppState:&ApplicationState,

	Path:&Path,
) -> Result<(), String> {
	let FolderURL = Url::from_directory_path(Path).map_err(|()| {
		format!("cannot build a directory URL for {}", Path.display())
	})?;

	let Name = Path
		.file_name()
		.and_then(|Name| Name.to_str())
		.map(str::to_string)
		.unwrap_or_else(|| Path.display().to_string());

	let Folder = WorkSpaceFolderStateDTO::New(FolderURL, Name, 0)
		.map_err(|Error| format!("workspace folder: {}", Error))?;

	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		AppHandle,
		&AppState.Workspace,
		vec![Folder],
	);

	Ok(())
}

use std::path::Path;

use tauri::AppHandle;
use url::Url;

use crate::ApplicationState::{
	DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	State::{
		ApplicationState::Struct as ApplicationState,
		WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
	},
};
