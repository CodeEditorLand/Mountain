//! # LibraryMountain::RPC::Workspace::WorkspaceService: workspace RPC handle
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: constructs the handle with no workspace root.
//! - `Struct::with_root(Root: PathBuf) -> Self`: constructs the handle with
//!   `Root` as its workspace root.
//! - `Default::default() -> Self`: delegates to `Struct::new`.
//!
//! ## Limits
//!
//! - Does not perform file or workspace operations: file operations live
//!   elsewhere.
//! - Does not expose or use `workspace_root`: the field is private with no
//!   accessor.
use std::path::PathBuf;

/// File-and-workspace RPC service handle.
pub struct Struct {

	/// Optional workspace root directory.
	workspace_root:Option<PathBuf>,
}

impl Struct {

	/// Creates a new handle with no workspace root.
	pub fn new() -> Self { Self { workspace_root:None } }

	/// Creates a new handle with `Root` as its workspace root.
	pub fn with_root(Root:PathBuf) -> Self {
		Self { workspace_root:Some(Root) }
	}
}

impl Default for Struct {

	/// Creates a new handle through `Struct::new`.
	fn default() -> Self { Self::new() }
}
