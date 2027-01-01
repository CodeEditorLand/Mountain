//! # LibraryMountain::RPC::Service::Workspace::WorkspaceFolder: workspace folder DTO
//!
//! ## Contract
//!
//! - `WorkspaceWorkspaceFolderRowType`: serializable workspace folder DTO
//!   carrying `uri` and `name`.
//! - `MUST` round-trip through `serde` unchanged: every field is serialized.
//!
//! ## Limits
//!
//! - Does not validate the URI or resolve the folder on disk.

/// Workspace folder: identifies a workspace folder by URI and display name.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceWorkspaceFolderRowType {
	/// Folder URI.
	pub uri: String,

	/// Folder display name.
	pub name: String,
}

use serde::{Deserialize, Serialize};
