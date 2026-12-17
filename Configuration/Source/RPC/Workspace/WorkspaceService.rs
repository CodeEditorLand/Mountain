//! # Mountain::RPC::Workspace::WorkspaceService: workspace RPC handle
//!
//! ## What this is
//!
//! File-and-workspace RPC service handle holding an optional
//! `workspace_root`, with `new` (no root), `with_root` and `Default`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: handle only; file operations live elsewhere.
use std::path::PathBuf;

/// File-and-workspace RPC service handle.
pub struct Struct {
	workspace_root:Option<PathBuf>,
}

/// Creates a new `Struct` with no workspace root.
impl Struct {
	pub fn new() -> Self { Self { workspace_root:None } }

	pub fn with_root(Root:PathBuf) -> Self {
		Self { workspace_root:Some(Root) }
	}
}

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
