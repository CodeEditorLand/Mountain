//! # LibraryMountain::Binary::IPC::WorkSpaceFolderCommand: workspace folder IPC
//!
//! ## Contract
//!
//! - `MountainWorkSpaceOpenFolder(AppHandle, State<Arc<ApplicationState>>,
//!   Vec<String>) -> Result<Vec<WorkSpaceFolderPayload>, String>`: validates
//!   each path, replaces the folder set, broadcasts the change and returns the
//!   new list.
//! - `MountainWorkSpaceListFolders(State<Arc<ApplicationState>>) ->
//!   Result<Vec<WorkSpaceFolderPayload>, String>`: returns the current folder
//!   set without mutating state.
//! - `MountainWorkSpaceCloseAllFolders(AppHandle, State<Arc<ApplicationState>>)
//!   -> Result<Value, String>`: clears the set, broadcasts the removal and
//!   returns `Value::Null`.
//! - Refuses an empty path list, a malformed `file:` URL, a non-directory path
//!   and a URL build failure with `Err(String)` before mutating the set
//!   (mechanism: `Result` via `?`, `M!` guard and `map_err`).
//!
//! ## Limits
//!
//! - A path that cannot be canonicalised falls back to the raw path rather than
//!   failing.
//! - Does not verify the caller is a trusted webview beyond Tauri IPC.
//! - `External contract:` the `#[tauri::command]` names are the wire names.

use std::{path::PathBuf, sync::Arc};

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tauri::{AppHandle, State};

use url::Url;

use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	dev_log,
};

/// JSON-serialisable record returned to Sky for every folder in the set.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkSpaceFolderPayload {

	/// Directory URL (`file://...`) for the folder.
	pub URI:String,

	/// Display name (last path component, or the raw input as fallback).
	pub Name:String,

	/// Zero-based position of the folder in the open set.
	pub Index:usize,
}

impl From<&WorkSpaceFolderStateDTO> for WorkSpaceFolderPayload {

	fn from(Dto:&WorkSpaceFolderStateDTO) -> Self {
		Self { Index:Dto.Index, Name:Dto.Name.clone(), URI:Dto.URI.to_string() }
	}
}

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
) -> Result<Vec<WorkSpaceFolderPayload>, String> {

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

	UpdateWorkSpaceFoldersAndBroadcast(
		&app_handle,

		&state.Workspace,

		Folders.clone(),
	);

	dev_log!(
		"lifecycle",

		"[WorkSpaceFolderCommand] Opened {} folder(s); first URI={}",

		Folders.len(),

		Folders.first().map(|F| F.URI.as_str()).unwrap_or("")
	);

	Ok(Folders.iter().map(WorkSpaceFolderPayload::from).collect())
}

/// Return the current workspace folder set without mutating anything.
///
/// Never returns `Err`; the `Result` matches the Tauri command convention.
#[tauri::command]
pub async fn MountainWorkSpaceListFolders(
	state:State<'_, Arc<ApplicationState>>,
) -> Result<Vec<WorkSpaceFolderPayload>, String> {

	Ok(state
		.Workspace
		.GetWorkSpaceFolders()
		.iter()
		.map(WorkSpaceFolderPayload::from)
		.collect())
}

/// Close every workspace folder - equivalent to VS Code's
/// `workbench.action.closeFolder`. Extensions that subscribe to
/// `onDidChangeWorkspaceFolders` receive an event whose `removed` array
/// contains every previously-open folder. Never returns `Err`.
#[tauri::command]
pub async fn MountainWorkSpaceCloseAllFolders(
	app_handle:AppHandle,

	state:State<'_, Arc<ApplicationState>>,
) -> Result<Value, String> {

	UpdateWorkSpaceFoldersAndBroadcast(
		&app_handle,

		&state.Workspace,

		Vec::new(),
	);

	dev_log!("lifecycle", "[WorkSpaceFolderCommand] All folders closed");

	Store::Discard::Ack(Store::Discard::Reason::New(
		"BinaryIPC:WorkSpaceFolderCommand",
	))
}
