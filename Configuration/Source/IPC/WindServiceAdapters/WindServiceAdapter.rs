//! # LibraryMountain::IPC::WindServiceAdapters::WindServiceAdapter: service factory
//!
//! ## Contract
//!
//! - `new(runtime:Arc<ApplicationRunTime>) -> Self`: stores the runtime used to
//!   resolve providers.
//! - `ConvertToWindConfiguration(mountain_config:serde_json::Value) ->
//!   Result<WindDesktopConfiguration, String>`: parses Mountain's sandbox
//!   config and maps it to Wind's desktop configuration.
//! - `GetEnvironmentService()`, `GetFileService()`, `GetStorageService()`,
//!   `GetConfigurationService()` -> `Result<..., String>`: build the per-domain
//!   wrappers from runtime-required providers.
//! - Refuses unparseable Mountain configuration as `Err(String)` prefixed
//!   `Failed to parse Mountain configuration: ` (mechanism: `Result` /
//!   `Context`).
//!
//! ## Limits
//!
//! - Does not validate parsed configuration fields; `window_id` falls back to
//!   `1` when it cannot parse as `u32`.
//! - `ConvertToWindConfiguration` leaves launch-file, workspace, policies and
//!   logger fields empty and sets `fullscreen`, `disable_layout_restore` and
//!   `is_custom_zoom_level` to `Some(false)`.
//! - The `Get*Service` methods never return `Err`.

pub mod New;

pub mod ConvertToWindConfiguration;

pub mod GetEnvironmentService;

pub mod GetFileService;

pub mod GetStorageService;

pub mod GetConfigurationService;

/// Factory for Wind's service interfaces over Mountain's runtime.
pub struct WindServiceAdaptersWindServiceAdapter {
	/// Runtime whose environment resolves the required providers.
	pub(in crate::IPC::WindServiceAdapters) runtime: Arc<ApplicationRunTime>,
}

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::Provider::ConfigurationProvider as _,
	Environment::Requires::EnvironmentRequires as _,
	FileSystem::{Reader, Writer},
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};

use crate::{
	IPC::WindServiceAdapters::{
		MountainSandboxConfiguration::WindServiceAdaptersMountainSandboxConfiguration as MountainSandboxConfiguration,
		Types::{
			OSInfo::TypesOSInfo as OSInfo,
			Profiles::TypesProfiles as Profiles,
		},
		WindConfigurationService::WindServiceAdaptersWindConfigurationService as WindConfigurationService,
		WindDesktopConfiguration::WindServiceAdaptersWindDesktopConfiguration as WindDesktopConfiguration,
		WindEnvironmentService::WindServiceAdaptersWindEnvironmentService as WindEnvironmentService,
		WindFileService::WindServiceAdaptersWindFileService as WindFileService,
		WindStorageService::WindServiceAdaptersWindStorageService as WindStorageService,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
