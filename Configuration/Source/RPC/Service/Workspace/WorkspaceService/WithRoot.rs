//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService::WithRoot: rooted handle constructor

impl WorkspaceWorkspaceService {
	/// Creates a new handle with `Root` as its workspace root.
	pub fn with_root(Root: PathBuf) -> Self {
		Self { workspace_root: Some(Root) }
	}
}

use std::path::PathBuf;

use super::WorkspaceWorkspaceService;
