//! # Mountain::IPC::WindServiceHandlers::UI::WorkSpacesAddFolder
//!
//! ## What this is
//!
//! Wire method `workspaces:addFolder`: appends a folder built from argument 0
//! (URI) and argument 1 (name) at the next index and notifies through
//! `UpdateWorkSpaceFoldersAndNotify`.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: `"workspaces:addFolder requires uri as first
//!   argument"`; invalid URI: `"workspaces:addFolder invalid URI: …"`; DTO
//!   construction failure is ignored.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify,
	},
	IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_string,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	use url::Url;

	let URIStr = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or(
			"workspaces:addFolder requires uri as first argument".to_string(),
		)?
		.to_string();

	let Name = arg_string(&Arguments, 1);

	let Workspace = &RunTime.Environment.ApplicationState.Workspace;

	let mut Folders = Workspace.GetWorkSpaceFolders();

	let Index = Folders.len();

	let URI = Url::parse(&URIStr)
		.map_err(|E| format!("workspaces:addFolder invalid URI: {}", E))?;

	match WorkSpaceFolderStateDTO::New(URI, Name, Index) {
		Ok(Folder) => {
			Folders.push(Folder);

			UpdateWorkSpaceFoldersAndNotify(Workspace, Folders);
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}
