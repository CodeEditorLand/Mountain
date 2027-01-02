//! # LibraryMountain::IPC::ConfigurationBridge::Config::UpdateConfigurationFromWind: update configuration from Wind frontend

impl IPCConfigurationBridge {
	/// Update configuration from Wind frontend
	///
	/// # Errors
	/// Returns a string error when conversion, validation or a provider write
	/// fails.
	pub async fn UpdateConfigurationFromWind(
		&self,

		wind_config: WindDesktopConfiguration,
	) -> Result<(), String> {
		dev_log!(
			"config",
			"[ConfigurationBridge] Updating configuration from Wind"
		);

		// Convert Wind configuration to Mountain format
		let mountain_config =
			self.ConvertToMountainConfiguration(wind_config).await?;

		// Update Mountain's configuration system
		self.UpdateMountainConfiguration(mountain_config).await?;

		dev_log!(
			"config",
			"[ConfigurationBridge] Configuration updated successfully"
		);

		Ok(())
	}
}

use super::*;
