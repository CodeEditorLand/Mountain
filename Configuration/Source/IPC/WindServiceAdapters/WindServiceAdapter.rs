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

use std::sync::Arc;

use Common::{
	Configuration,
	Configuration::Provider::Trait as _,
	Environment::Requires::Trait as _,
	FileSystem::{Reader, Writer},
	Storage,
	Storage::Provider::Trait as _,
};

use crate::{
	IPC::WindServiceAdapters::{
		MountainSandboxConfiguration::Struct as MountainSandboxConfiguration,
		OSInfo::Struct as OSInfo,
		Profiles::Struct as Profiles,
		WindConfigurationService::Struct as WindConfigurationService,
		WindDesktopConfiguration::Struct as WindDesktopConfiguration,
		WindEnvironmentService::Struct as WindEnvironmentService,
		WindFileService::Struct as WindFileService,
		WindStorageService::Struct as WindStorageService,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Factory for Wind's service interfaces over Mountain's runtime.
pub struct Struct {

	/// Runtime whose environment resolves the required providers.
	pub(super) runtime:Arc<ApplicationRunTime>,
}

impl Struct {

	/// Creates the factory over `runtime`.
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("ipc", "[WindServiceAdapters] Creating Wind service adapter");

		Self { runtime }
	}

	/// Parses Mountain's sandbox configuration and converts it to Wind's
	/// desktop configuration.
	///
	/// # Errors
	///
	/// Returns `Failed to parse Mountain configuration: <error>` when
	/// `mountain_config` does not deserialize into the sandbox DTO.
	pub async fn ConvertToWindConfiguration(
		&self,

		mountain_config:serde_json::Value,
	) -> Result<WindDesktopConfiguration, String> {
		dev_log!(
			"ipc",

			"[WindServiceAdapters] Converting Mountain config to Wind config"
		);

		let config:MountainSandboxConfiguration = M!(serde_json::from_value(mountain_config)
				|> Context("Failed to parse Mountain configuration"))?;

		Ok(WindDesktopConfiguration {
			app_root:config.app_root,
			arch:config.arch,
			backup_path:Some(config.backup_path),
			disable_layout_restore:Some(false),
			files_to_diff:None,
			files_to_open_or_create:None,
			files_to_wait:None,
			fullscreen:Some(false),
			is_custom_zoom_level:Some(false),
			is_packaged:config.product_configuration.is_packaged,
			log_level:config.log_level.to_string(),
			loggers:vec![],
			os:OSInfo { release:std::env::consts::OS.to_string() },
			platform:config.platform,
			policies_data:None,
			profiles:Profiles {
				all:vec![],
				home:config.home_dir,
				profile:serde_json::Value::Null,
			},
			tauri_version:config.versions.mountain,
			temp_path:config.tmp_dir,
			user_data_path:config.user_data_dir,
			window_id:config.window_id.parse().unwrap_or(1),
			workspace:None,
			zoom_level:Some(config.zoom_level),
		})
	}

	/// Builds the Wind environment service.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetEnvironmentService(
		&self,
	) -> Result<WindEnvironmentService, String> {
		dev_log!(
			"ipc",

			"[WindServiceAdapters] Getting Wind environment service"
		);

		Ok(WindEnvironmentService::new())
	}

	/// Builds the Wind file service from the runtime's reader and writer
	/// providers.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetFileService(&self) -> Result<WindFileService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind file service");

		Ok(WindFileService::new(
			{
				let Eliminated:Arc<dyn Reader::Trait> =
					self.runtime.Environment.Require();

				Eliminated
			},

			{
				let Eliminated:Arc<dyn Writer::Trait> =
					self.runtime.Environment.Require();

				Eliminated
			},
		))
	}

	/// Builds the Wind storage service from the runtime's storage provider.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetStorageService(
		&self,
	) -> Result<WindStorageService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind storage service");

		Ok(WindStorageService::new({
			let Eliminated:Arc<dyn Storage::Provider::Trait> =
				self.runtime.Environment.Require();

			Eliminated
		}))
	}

	/// Builds the Wind configuration service from the runtime's configuration
	/// provider.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetConfigurationService(
		&self,
	) -> Result<WindConfigurationService, String> {
		dev_log!(
			"ipc",

			"[WindServiceAdapters] Getting Wind configuration service"
		);

		Ok(WindConfigurationService::new({
			let Eliminated:Arc<dyn Configuration::Provider::Trait> =
				self.runtime.Environment.Require();

			Eliminated
		}))
	}
}
