//! # Mountain::RPC::Workspace::WorkspaceFolder: workspace folder DTO
//!
//! ## What this is
//!
//! Single workspace folder DTO identifying a folder by URI and display name.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.
use serde::{Deserialize, Serialize};

/// Workspace folder: identifies a workspace folder by URI and display name.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub uri:String,

	pub name:String,
}
