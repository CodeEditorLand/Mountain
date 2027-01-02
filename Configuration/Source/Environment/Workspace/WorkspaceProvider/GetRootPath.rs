//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::GetRootPath: returns the single workspace folder's native path, if there is exactly one
//!
//! ## Contract
//!
//! - `Fn(<Folders>) -> Option<String>`: resolves the deprecated
//!   `workspace.rootPath` value from the open workspace folders.
//! - Folder URIs are selected through `GetWorkspaceScope::Fn(None, <URIs>)`:
//!   with no workspace configuration in play, `getWorkspaceScope`
//!   (`vs/platform/workspace/common/workspace.ts:266-274`) returns the single
//!   folder URI when exactly one folder is open and `None` for an empty window
//!   or a multi-root folder list.
//! - The selected URI is converted to its native filesystem path; a non-`file`
//!   URI has no native path and yields `None`.
//!
//! ## Limits
//!
//! - `None` is passed for the configuration on purpose: the existing
//!   `GetRootPath` contract keeps returning the folder path when a workspace
//!   file is open with exactly one folder, so the configuration must not win
//!   the scope selection here.
//! - A single-folder workspace whose URI cannot be converted to a native path
//!   (for example a remote or untitled URI) yields `None`.

/// Returns the single workspace folder's native path, if there is exactly one.
pub fn Fn(Folders: &[WorkSpaceFolderStateDTO]) -> Option<String> {
	GetWorkspaceScope::Fn(None, &{
		let Eliminated: Vec<Url> =
			Folders.iter().map(|Folder| Folder.URI.clone()).collect();

		Eliminated
	})
	.and_then(|URI| URI.to_file_path().ok())
	.map(|Path| Path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod Test;

use url::Url;

use super::GetWorkspaceScope;
use crate::ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO;
