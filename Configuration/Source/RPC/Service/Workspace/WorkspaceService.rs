//! # LibraryMountain::RPC::Service::Workspace::WorkspaceService: workspace RPC handle
//!
//! ## Contract
//!
//! - `New::Fn() -> Self` (`new`): constructs the handle with no workspace root.
//! - `WithRoot::Fn(Root: PathBuf) -> Self` (`with_root`): constructs the handle
//!   with `Root` as its workspace root.
//! - `ImplDefault`: delegates to `Struct::new`.
//! - `Root::Fn(&self) -> Option<&Path>` (`root`): reports the configured
//!   workspace root, if any.
//!
//! ## Limits
//!
//! - Does not perform file or workspace operations: file operations live
//!   elsewhere.
//! - The root is only exposed through `Root::Fn`; no handler currently consumes
//!   this handle.

/// File-and-workspace RPC service handle.
pub struct WorkspaceWorkspaceService {

	/// Optional workspace root directory.
	workspace_root:Option<PathBuf>,
}

pub mod New;

pub mod WithRoot;

pub mod ImplDefault;

pub mod Root;

use std::path::PathBuf;
