//! # Mountain::IPC::WindServiceHandlers::UI::WorkSpacesRemoveFolder
//!
//! ## What this is
//!
//! Wire method `workspaces:removeFolder`: removes the folder matching argument
//! 0, re-indexes the remaining folders and notifies through
//! `UpdateWorkSpaceFoldersAndNotify`.
//!
//! ## What it refuses
//!
//! - A missing or non-string URI: `"workspaces:removeFolder requires uri as
//!   first argument"`.

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {
	let URIStr = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or(
			"workspaces:removeFolder requires uri as first argument"
				.to_string(),
		)?
		.to_string();

	let Workspace = &RunTime.Environment.ApplicationState.Workspace;

	let mut Folders = Workspace.GetWorkSpaceFolders();

	Folders.retain(|F| F.URI.to_string() != URIStr);

	for (I, F) in Folders.iter_mut().enumerate() {
		F.Index = I;
	}

	UpdateWorkSpaceFoldersAndNotify(Workspace, Folders);

	Ok(Value::Null)
}
