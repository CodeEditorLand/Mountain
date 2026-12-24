//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService::WithRoot: rooted handle constructor

use std::path::PathBuf;

use super::Struct;

impl Struct {
	/// Creates a new handle with `Root` as its workspace root.
	pub fn with_root(Root:PathBuf) -> Self {
		Self { workspace_root:Some(Root) }
	}
}
