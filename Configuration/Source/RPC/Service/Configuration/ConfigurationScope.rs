//! # LibraryMountain::RPC::Service::Configuration::ConfigurationScope: config scope enum
//!
//! ## Contract
//!
//! - `ConfigurationConfigurationScopeEnumType`: configuration scope with variants `Global`, `Workspace` and
//!   `Folder`.
//! - `MUST` serialize variant names verbatim as `Global`, `Workspace` and
//!   `Folder` (mechanism: derived `Serialize`/`Deserialize`).
//!
//! ## Limits
//!
//! - Does not define precedence or resolution between scopes; it only names
//!   them.

/// Configuration scope: Global, Workspace, or Folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConfigurationConfigurationScopeEnumType {

	/// Global configuration scope.
	Global,

	/// Workspace configuration scope.
	Workspace,

	/// Folder configuration scope.
	Folder,
}

use serde::{Deserialize, Serialize};
