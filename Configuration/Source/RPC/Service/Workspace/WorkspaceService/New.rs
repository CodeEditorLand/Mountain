//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService::New: handle constructor

use super::Struct;

impl Struct {
	/// Creates a new handle with no workspace root.
	pub fn new() -> Self { Self { workspace_root:None } }
}
