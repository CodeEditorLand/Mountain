//! # Mountain::IPC::WindServiceHandlers::UI::WorkSpacesGetFolders
//!
//! ## What this is
//!
//! Wire method `workspaces:getFolders`: returns every workspace folder as
//! `{uri, name, index}`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: pure read of shared state.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let Folders =
		(&RunTime.Environment.ApplicationState.Workspace).GetWorkSpaceFolders();

	let FolderList:Vec<Value> = Folders
		.iter()
		.enumerate()
		.map(|(Index, Folder)| {
			json!({
				"uri": Folder.URI.to_string(),
				"name": Folder.Name,
				"index": Index,
			})
		})
		.collect();

	Ok(json!(FolderList))
}
