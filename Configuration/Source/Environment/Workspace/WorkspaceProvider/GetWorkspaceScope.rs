//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::GetWorkspaceScope: selects the workbench scope URI for a workspace
//!
//! ## Contract
//!
//! - `Fn(<Configuration>, <Folders>) -> Option<Url>`: adapts VS Code
//!   `getWorkspaceScope` (`vs/platform/workspace/common/workspace.ts:266-274`).
//! - Returns the workspace configuration URI when one is present, regardless of
//!   the folder count; otherwise returns the single folder URI when there is
//!   exactly one folder; otherwise returns `None` (empty window, or multiple
//!   folders without a workspace file).
//!
//! ## Limits
//!
//! - The caller supplies the workspace configuration URI and folder URIs
//!   directly (for Mountain state, `GetConfigurationPath` converted to a
//!   `file://` URL and each `WorkSpaceFolderStateDTO::URI`).

/// Selects the workbench scope URI for a workspace.
pub fn Fn(Configuration: Option<&Url>, Folders: &[Url]) -> Option<Url> {
	if let Some(Configuration) = Configuration {
		return Some(Configuration.clone());
	}

	if Folders.len() == 1 {
		return Some(Folders[0].clone());
	}

	None
}

#[cfg(test)]
mod Test;

use url::Url;
