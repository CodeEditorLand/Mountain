//! # LibraryMountain::IPC::WindServiceAdapters::WindServiceAdapter::ConvertToWindConfiguration: parses Mountain's sandbox configuration and converts it to Wind's desktop configuration

impl WindServiceAdaptersWindServiceAdapter {
	/// Parses Mountain's sandbox configuration and converts it to Wind's
	/// desktop configuration.
	///
	/// # Errors
	///
	/// Returns `Failed to parse Mountain configuration: <error>` when
	/// `mountain_config` does not deserialize into the sandbox DTO.
	pub async fn ConvertToWindConfiguration(
		&self,

		mountain_config: serde_json::Value,
	) -> Result<WindDesktopConfiguration, String> {
		dev_log!(
			"ipc",
			"[WindServiceAdapters] Converting Mountain config to Wind config"
		);

		let config: MountainSandboxConfiguration = M!(serde_json::from_value(mountain_config)
				|> Context("Failed to parse Mountain configuration"))?;

		Ok(WindDesktopConfiguration {
			app_root: config.app_root,
			arch: config.arch,
			backup_path: Some(config.backup_path),
			disable_layout_restore: Some(false),
			files_to_diff: None,
			files_to_open_or_create: None,
			files_to_wait: None,
			fullscreen: Some(false),
			is_custom_zoom_level: Some(false),
			is_packaged: config.product_configuration.is_packaged,
			log_level: config.log_level.to_string(),
			loggers: vec![],
			os: OSInfo { release: std::env::consts::OS.to_string() },
			platform: config.platform,
			policies_data: None,
			profiles: Profiles {
				all: vec![],
				home: config.home_dir,
				profile: serde_json::Value::Null,
			},
			tauri_version: config.versions.mountain,
			temp_path: config.tmp_dir,
			user_data_path: config.user_data_dir,
			window_id: config.window_id.parse().unwrap_or(1),
			workspace: None,
			zoom_level: Some(config.zoom_level),
		})
	}
}

use super::*;
