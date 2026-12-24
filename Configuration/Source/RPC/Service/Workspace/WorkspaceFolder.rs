//! # LibraryMountain::RPC::Service::Workspace::WorkspaceFolder: workspace folder DTO
//!
//! ## Contract
//!
//! - `Struct`: serializable workspace folder DTO carrying `uri` and `name`.
//! - `MUST` round-trip through `serde` unchanged: every field is serialized.
//!
//! ## Limits
//!
//! - Does not validate the URI or resolve the folder on disk.
use serde::{Deserialize, Serialize};

/// Workspace folder: identifies a workspace folder by URI and display name.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Folder URI.
	pub uri:String,

	/// Folder display name.
	pub name:String,
}
