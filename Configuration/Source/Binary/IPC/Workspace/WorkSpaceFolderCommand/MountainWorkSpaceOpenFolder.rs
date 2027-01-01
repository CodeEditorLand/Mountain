//! # LibraryMountain::Binary::IPC::Workspace::WorkSpaceFolderCommand::MountainWorkSpaceOpenFolder: open folders
//!
//! ## Contract
//!
//! - `MountainWorkSpaceOpenFolder(AppHandle, State<Arc<ApplicationState>>,
//!   Vec<String>) -> Result<Vec<WorkSpaceFolderPayload::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType>, String>`:
//!   validates each path, replaces the folder set, broadcasts the change and
//!   returns the new list.
//! - Refuses an empty path list, a malformed `file:` URL, a non-directory path
//!   and a URL build failure with `Err(String)` before mutating the set.
//!
//! ## Limits
//!
//! - A path that cannot be canonicalised falls back to the raw path rather than
//!   failing.
//! - Does not verify the caller is a trusted webview beyond Tauri IPC.
//! - `External contract:` the `#[tauri::command]` name is the wire name.

/// Open one or more workspace folders, replacing any currently-open set.
///
/// Returns the new folder list so Sky can update its sidebar without a
/// round-trip. The caller should pass absolute filesystem paths; URLs are
/// accepted and parsed, but Tauri dialog results are typically paths.
///
/// # Errors
///
/// Returns an error string when `paths` is empty, a `file:` URL is malformed,
/// a path is not a directory, a directory URL cannot be built, or a folder DTO
/// cannot be constructed. The existing folder set is left untouched.
#[tauri::command]
pub async fn MountainWorkSpaceOpenFolder(
	app_handle:AppHandle,

	state:State<'_, Arc<ApplicationState>>,

	paths:Vec<String>,
) -> Result<Vec<WorkSpaceFolderPayload::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType>, String> {

	if paths.is_empty() {
		return Err("No paths provided".to_string());
	}

	let mut Folders:Vec<WorkSpaceFolderStateDTO> =
		Vec::with_capacity(paths.len());

	for (Index, Raw) in paths.iter().enumerate() {
		Folders.push(WorkSpaceFolderStateDTO::New(
			if Raw.starts_with("file:") {
				Url::parse(Raw).map_err(|Error| {
					format!("Invalid file URL {}: {}", Raw, Error)
				})?
			} else {
				let Path = PathBuf::from(Raw);

				M!(Guard(
					Path.is_dir(),

					format!("Not a directory: {}", Path.display())
				));

				let Canonical = Path.canonicalize().unwrap_or(Path.clone());

				Url::from_directory_path(&Canonical).map_err(|()| {
					format!(
						"Failed to build directory URL for {}",

						Canonical.display()
					)
				})?
			},

			PathBuf::from(Raw)
				.file_name()
				.and_then(|N| N.to_str())
				.map(str::to_string)
				.unwrap_or_else(|| Raw.clone()),

			Index,
		)?);
	}

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		&app_handle,

		state.inner(),

		Folders.clone(),

		true,
	);

	#[cfg(feature = "ReactorWorkspaceState")]
	UpdateWorkSpaceFoldersAndBroadcast::Fn(
		&app_handle,

		state.inner(),

		Folders.clone(),

		true,
	)
	.await;

	dev_log!(
		"lifecycle",

		"[WorkSpaceFolderCommand] Opened {} folder(s); first URI={}",

		Folders.len(),

		Folders.first().map(|F| F.URI.as_str()).unwrap_or("")
	);

	Ok(Folders.iter().map(WorkSpaceFolderPayload::WorkSpaceFolderCommandWorkSpaceFolderPayloadRowType::from).collect())
}

use std::{path::PathBuf, sync::Arc};

use tauri::{AppHandle, State};

use url::Url;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::StateApplicationState as ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	dev_log,
};

use super::WorkSpaceFolderPayload;
