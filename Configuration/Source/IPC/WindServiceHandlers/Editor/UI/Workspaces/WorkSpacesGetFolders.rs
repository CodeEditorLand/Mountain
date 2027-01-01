//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesGetFolders: list workspace folders
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: handles wire method
//!   `workspaces:getFolders`; returns a JSON array of `{ index, name, uri }`
//!   for every workspace folder.
//! - `MUST` return `Ok`; the handler has no error path (mechanism: constant
//!   `Ok` body).
//!
//! ## Limits
//!
//! - `index` is the array enumeration position, not the stored `Folder.Index`.
//! - `name` is the stored folder name; the URI is stringified with
//!   `URL::to_string`.

/// Returns every workspace folder as `{ index, name, uri }`.
///
/// # Errors
///
/// Never returns `Err`.
pub async fn Fn(RunTime: Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Folders =
		(&RunTime.Environment.ApplicationState.Workspace).GetWorkSpaceFolders();

	let FolderList: Vec<Value> = Folders
		.iter()
		.enumerate()
		.map(|(Index, Folder)| {
			json!({
				"index": Index,
				"name": Folder.Name,
				"uri": Folder.URI.to_string(),
			})
		})
		.collect();

	Ok(json!(FolderList))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
