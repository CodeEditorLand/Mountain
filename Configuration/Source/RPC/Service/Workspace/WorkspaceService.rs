//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService: workspace RPC handle
//!
//! ## Contract
//!
//! - `New::Fn() -> Self` (`new`): constructs the handle with no workspace root.
//! - `WithRoot::Fn(Root: PathBuf) -> Self` (`with_root`): constructs the handle
//!   with `Root` as its workspace root.
//! - `ImplDefault`: delegates to `Struct::new`.
//!
//! ## Limits
//!
//! - Does not perform file or workspace operations: file operations live
//!   elsewhere.
//! - Does not expose or use `workspace_root`: the field is private with no
//!   accessor.

/// File-and-workspace RPC service handle.
pub struct Struct {

	/// Optional workspace root directory.
	workspace_root:Option<PathBuf>,
}

pub mod New;

pub mod WithRoot;

pub mod ImplDefault;

use std::path::PathBuf;
