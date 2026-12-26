//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesRemoveFolder: remove workspace folders by URI
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `workspaces:removeFolder`; removes every folder whose stringified URI
//!   equals argument 0, re-indexes the remaining folders from 0 and notifies
//!   through `UpdateWorkSpaceFoldersAndNotify`; returns `null`.
//! - Refuses a missing or non-string URI by returning `"workspaces:removeFolder
//!   requires uri as first argument"` (mechanism: `Option`/`ok_or`).
//!
//! ## Limits
//!
//! - Compares raw URI strings without parsing or normalisation, so equivalent
//!   spellings do not match.
//! - Removing a URI that matches nothing still returns `null`; the notification
//!   is skipped when the folder set is unchanged (mechanism:
//!   `UpdateWorkSpaceFoldersAndNotify` delta check).
//! - The notification is spawned on the current tokio runtime and dropped when
//!   none is available.

/// Removes workspace folders matching argument 0 and re-indexes the rest.
///
/// # Errors
///
/// Returns `workspaces:removeFolder requires uri as first argument` when
/// argument 0 is missing or not a string.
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

	#[cfg(not(feature = "ReactorWorkspaceState"))]
	UpdateWorkSpaceFoldersAndNotify(Workspace, Folders);

	#[cfg(feature = "ReactorWorkspaceState")]
	UpdateWorkSpaceFoldersAndNotify(Workspace, Folders).await;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"UI:WorkSpacesRemoveFolder",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify::Fn as UpdateWorkSpaceFoldersAndNotify,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
