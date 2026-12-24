//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService::ImplDefault: handle `Default`

use super::Struct;

impl Default for Struct {
	/// Creates a new handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
