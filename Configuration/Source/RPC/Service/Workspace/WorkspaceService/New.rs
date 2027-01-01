//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService::New: handle constructor

impl WorkspaceWorkspaceService {
	/// Creates a new handle with no workspace root.
	pub fn new() -> Self { Self { workspace_root: None } }
}

use super::WorkspaceWorkspaceService;
