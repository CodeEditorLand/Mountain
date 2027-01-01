//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService::Root: workspace root accessor
//!
//! ## Contract
//!
//! - `Fn(&self) -> Option<&Path>` (`root`): returns the root supplied to
//!   `with_root`, or `None` for a handle built with `new` / `Default`.
//!
//! ## Limits
//!
//! - Borrows the handle's root; it does not canonicalize or check that the path
//!   exists.

impl WorkspaceWorkspaceService {
	/// Returns the workspace root this handle was constructed with.
	pub fn root(&self) -> Option<&std::path::Path> {
		self.workspace_root.as_deref()
	}
}

use super::WorkspaceWorkspaceService;

#[cfg(test)]
mod Test {
	/// `new` has no root; `with_root` round-trips the supplied path.
	#[test]
	fn Root_Reflects_The_Constructor() {
		assert!(
			super::super::WorkspaceWorkspaceService::new().root().is_none()
		);

		assert_eq!(
			super::super::WorkspaceWorkspaceService::with_root(
				std::path::PathBuf::from("/tmp/land-workspace",)
			)
			.root(),
			Some(std::path::Path::new("/tmp/land-workspace"))
		);
	}
}
