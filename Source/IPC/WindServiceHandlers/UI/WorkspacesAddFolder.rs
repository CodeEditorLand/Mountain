//! Wire method: `workspaces:addFolder`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::WorkspaceFolderStateDTO::WorkspaceFolderStateDTO,
		State::WorkspaceState::WorkspaceDelta::UpdateWorkspaceFoldersAndNotify,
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

	let mut Folders = Workspace.GetWorkspaceFolders();

	let Index = Folders.len();

	let URI = Url::parse(&URIStr)
		.map_err(|E| format!("workspaces:addFolder invalid URI: {}", E))?;

	match WorkspaceFolderStateDTO::New(URI, Name, Index) {
		Ok(Folder) => {
			Folders.push(Folder);

			UpdateWorkspaceFoldersAndNotify(Workspace, Folders);
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}
