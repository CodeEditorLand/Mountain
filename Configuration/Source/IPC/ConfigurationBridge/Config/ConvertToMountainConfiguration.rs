//! # LibraryMountain::IPC::ConfigurationBridge::Config::ConvertToMountainConfiguration: convert Wind configuration to Mountain format

impl IPCConfigurationBridge {
	/// Convert Wind configuration to Mountain format
	pub(in crate::IPC::ConfigurationBridge) async fn ConvertToMountainConfiguration(
		&self,

		wind_config: WindDesktopConfiguration,
	) -> Result<serde_json::Value, String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Converting Wind config to Mountain format"
		);

		Ok(serde_json::json!({
			"app_root": wind_config.app_root,
			"arch": wind_config.arch,
			"backup_path": M!(wind_config.backup_path |> Default),
			"home_dir": wind_config.profiles.home,
			"is_packaged": wind_config.is_packaged,
			"log_level": wind_config.log_level,
			"machine_id": self.GenerateMachineID().await.unwrap_or_else(|e| {
			dev_log!(
				"config",

				"warn: [ConfigurationBridge] Failed to generate machine ID: {}",

				e
			);

			"wind-machine-fallback".to_string()
		}),
			"platform": wind_config.platform,
			"session_id": self.GenerateSessionID().await.unwrap_or_else(|e| {
			dev_log!(
				"config",

				"warn: [ConfigurationBridge] Failed to generate session ID: {}",

				e
			);

			"wind-session-fallback".to_string()
		}),
			"tmp_dir": wind_config.temp_path,
			"user_data_dir": wind_config.user_data_path,
			"window_id": wind_config.window_id.to_string(),
			"zoom_level": wind_config.zoom_level.unwrap_or(0.0),
		}))
	}
}

use super::*;
