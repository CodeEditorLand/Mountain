//! # Mountain::RPC::Configuration::ConfigurationScope: config scope enum
//!
//! ## What this is
//!
//! Scope of a configuration entry: `Global`, `Workspace` or `Folder`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.
use serde::{Deserialize, Serialize};

/// Configuration scope: Global, Workspace, or Folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Enum {
	Global,

	Workspace,

	Folder,
}
