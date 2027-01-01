//! # LibraryMountain::IPC::WindServiceHandlers::Editor::UI::Workspaces::WorkSpacesAddFolder: append a workspace folder
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: handles wire method
//!   `workspaces:addFolder`; parses argument 0 as a URI, takes the name from
//!   argument 1 (default `""`), builds a folder at index `len(folders)`,
//!   appends it and notifies through `UpdateWorkSpaceFoldersAndNotify`; returns
//!   `null`.
//! - When the add creates or changes the folder-only workspace identity (for
//!   example the first folder of an empty window),
//!   `UpdateWorkSpaceFoldersAndNotify` reconciles the workspace memento: it
//!   derives the identifier from the folder URI, publishes
//!   `WorkSpaceMementoPath` and hydrates the snapshot before the delta is
//!   dispatched. Adding a non-identity folder preserves the live snapshot.
//! - `MUST` ignore a folder DTO construction failure and return `null` without
//!   adding (mechanism: `match` on `Result`).
//! - Refuses a missing or non-string URI by returning `"workspaces:addFolder
//!   requires uri as first argument"` (mechanism: `Option`/`ok_or`).
//! - Refuses an invalid URI by returning `"workspaces:addFolder invalid URI:
//!   <error>"` (mechanism: `M!`/`Context` and `Result`).
//!
//! ## Limits
//!
//! - A name longer than the DTO limit or a folder count at the DTO cap is
//!   dropped silently (mechanism: `WorkSpaceFolderStateDTO::New` returns `Err`,
//!   which is ignored).
//! - The notification is spawned on the current tokio runtime and dropped when
//!   none is available.
//! - Does not check for duplicate URIs.

/// Appends a workspace folder built from arguments 0 and 1 and notifies.
///
/// # Errors
///
/// Returns `workspaces:addFolder requires uri as first argument` when argument
/// 0 is missing or not a string, and `workspaces:addFolder invalid URI:
/// <error>` when the URI cannot be parsed.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let URIStr = Arguments
		.first()
		.and_then(|V| V.as_str())
		.ok_or(
			"workspaces:addFolder requires uri as first argument".to_string(),
		)?
		.to_string();

	let Name = ArgString(&Arguments, 1);

	let ApplicationState = &RunTime.Environment.ApplicationState;

	let mut Folders = (&ApplicationState.Workspace).GetWorkSpaceFolders();

	let Index = Folders.len();

	match WorkSpaceFolderStateDTO::New(
		M!(Url::parse(&URIStr) |> Context("workspaces:addFolder invalid URI"))?,

		Name,

		Index,
	) {
		Ok(Folder) => {
			Folders.push(Folder);

			#[cfg(not(feature = "ReactorWorkspaceState"))]
			UpdateWorkSpaceFoldersAndNotify(ApplicationState, Folders);

			#[cfg(feature = "ReactorWorkspaceState")]
			UpdateWorkSpaceFoldersAndNotify(ApplicationState, Folders).await;
		},

		Err(_) => {},
	}

	use url::Url;

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"UI:WorkSpacesAddFolder",
		),
	)
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	ApplicationState::{
		DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
		State::WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndNotify::Fn as UpdateWorkSpaceFoldersAndNotify,
	},
	IPC::WindServiceHandlers::Shared::Utilities::Wire::JSONValueHelpers::ArgString::Fn as ArgString,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
};
