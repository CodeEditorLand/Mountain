//! # LibraryMountain::IPC::WindServiceAdapters::MountainSandboxConfiguration: DTO
//!
//! ## Contract
//!
//! - `WindServiceAdaptersMountainSandboxConfiguration`: deserializable Mountain
//!   sandbox configuration consumed by
//!   `WindServiceAdapter::ConvertToWindConfiguration`, with nested `Versions`,
//!   `NLSConfiguration` and `ProductConfiguration` DTOs.
//! - `MUST` keep the serde field names as the wire keys (mechanism: derived
//!   `Serialize` / `Deserialize` with no rename).
//!
//! ## Limits
//!
//! - Does not validate identifiers, paths, versions or locale data.
//! - The DTOs are restricted to the `WindServiceAdapters` module tree via
//!   `pub(super)`; they are not public outside that parent.
//!
//! Cohesive mechanism: `Versions`, `NLSConfiguration` and
//! `ProductConfiguration` are nested constituents of
//! `WindServiceAdaptersMountainSandboxConfiguration`'s payload; splitting them
//! would separate the DTO from its only owner.

/// Mountain's sandbox-configuration payload.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(in crate::IPC::WindServiceAdapters) struct WindServiceAdaptersMountainSandboxConfiguration
{
	/// Window identifier string parsed to `u32` by the adapter.
	pub window_id: String,

	/// Stable machine identifier.
	pub machine_id: String,

	/// Current session identifier.
	pub session_id: String,

	/// Numeric log level stringified into Wind's `log_level`.
	pub log_level: i32,

	/// User environment variables.
	pub user_env: BBTreeMap<String, String>,

	/// Application root directory.
	pub app_root: String,

	/// Application name.
	pub app_name: String,

	/// Custom URI scheme registered by the application.
	pub app_uri_scheme: String,

	/// Application UI language code.
	pub app_language: String,

	/// Application host name.
	pub app_host: String,

	/// Target platform identifier.
	pub platform: String,

	/// Target CPU architecture.
	pub arch: String,

	/// Component versions.
	pub versions: Versions::MountainSandboxConfigurationVersions,

	/// Executable path.
	pub exec_path: String,

	/// User home directory.
	pub home_dir: String,

	/// Temporary directory.
	pub tmp_dir: String,

	/// User data directory.
	pub user_data_dir: String,

	/// Backup directory path.
	pub backup_path: String,

	/// Bundled resources path.
	pub resources_path: String,

	/// Working directory for the VS Code-compatible host.
	pub vscode_cwd: String,

	/// Natural-language support data.
	pub nls: NLSConfiguration::MountainSandboxConfigurationNLSConfiguration,

	/// Product identity and packaging data.
	pub product_configuration:
		ProductConfiguration::MountainSandboxConfigurationProductConfiguration,

	/// Initial zoom level.
	pub zoom_level: f64,
}

pub mod Versions;

pub mod NLSConfiguration;

pub mod ProductConfiguration;

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;
