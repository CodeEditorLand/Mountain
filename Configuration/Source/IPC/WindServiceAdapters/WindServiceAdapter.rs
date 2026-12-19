//! # Mountain::IPC::WindServiceAdapters::WindServiceAdapter
//!
//! ## What this is
//!
//! Bridge between Mountain's runtime and Wind's service interfaces:
//! `ConvertToWindConfiguration` turns the sandbox config into
//! `WindDesktopConfiguration`; `GetEnvironmentService`, `GetFileService`,
//! `GetStorageService` and `GetConfigurationService` produce the per-domain
//! wrappers from `Requires` providers.
//!
//! ## What it refuses
//!
//! - Unparseable Mountain configuration: `"Failed to parse Mountain
//!   configuration: …"`.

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

pub struct Struct {
	pub(super) runtime:Arc<ApplicationRunTime>,
}

impl Struct {
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("ipc", "[WindServiceAdapters] Creating Wind service adapter");

		Self { runtime }
	}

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

	pub async fn GetEnvironmentService(
		&self,
	) -> Result<WindEnvironmentService, String> {
		dev_log!(
			"ipc",
			"[WindServiceAdapters] Getting Wind environment service"
		);

		Ok(WindEnvironmentService::new())
	}

	pub async fn GetFileService(&self) -> Result<WindFileService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind file service");

		let file_system_reader:Arc<dyn Reader::Trait> =
			self.runtime.Environment.Require();

		let file_system_writer:Arc<dyn Writer::Trait> =
			self.runtime.Environment.Require();

		Ok(WindFileService::new(file_system_reader, file_system_writer))
	}

	pub async fn GetStorageService(
		&self,
	) -> Result<WindStorageService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind storage service");

		let storage:Arc<dyn Storage::Provider::Trait> =
			self.runtime.Environment.Require();

		Ok(WindStorageService::new(storage))
	}

	pub async fn GetConfigurationService(
		&self,
	) -> Result<WindConfigurationService, String> {
		dev_log!(
			"ipc",
			"[WindServiceAdapters] Getting Wind configuration service"
		);

		let config:Arc<dyn Configuration::Provider::Trait> =
			self.runtime.Environment.Require();

		Ok(WindConfigurationService::new(config))
	}
}
